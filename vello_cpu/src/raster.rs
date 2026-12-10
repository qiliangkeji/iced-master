use crate::core::image as raster;
use crate::core::{Color, Image, Rectangle, Size};
use crate::graphics;

use rustc_hash::{FxHashMap, FxHashSet};

use std::cell::RefCell;
use std::collections::hash_map;
use std::sync::Arc;

#[derive(Debug)]
pub struct Pipeline {
    cache: RefCell<Cache>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self {
            cache: RefCell::new(Cache::default()),
        }
    }

    pub fn load(&self, handle: &raster::Handle) -> Result<raster::Allocation, raster::Error> {
        let mut cache = self.cache.borrow_mut();
        let image = cache.allocate(handle)?;

        #[allow(unsafe_code)]
        Ok(unsafe {
            raster::allocate(
                handle,
                Size::new(u32::from(image.width()), u32::from(image.height())),
            )
        })
    }

    pub fn dimensions(&self, handle: &raster::Handle) -> Option<Size<u32>> {
        let mut cache = self.cache.borrow_mut();
        let image = cache.allocate(handle).ok()?;

        Some(Size::new(
            u32::from(image.width()),
            u32::from(image.height()),
        ))
    }

    pub fn draw(
        &mut self,
        image: &Image,
        bounds: Rectangle,
        renderer: &mut vello_cpu::RenderContext,
        scale_factor: f32,
    ) {
        let mut cache = self.cache.borrow_mut();

        let Ok(pixmap) = cache.allocate(&image.handle) else {
            return;
        };

        let width = f32::from(pixmap.width());
        let height = f32::from(pixmap.height());
        let width_scale = bounds.width / width;
        let height_scale = bounds.height / height;

        let transform = vello_cpu::kurbo::Affine::translate(vello_cpu::kurbo::Vec2::new(
            -f64::from(width) / 2.0,
            -f64::from(height) / 2.0,
        ))
        .then_rotate(f64::from(image.rotation.0))
        .then_translate(vello_cpu::kurbo::Vec2::new(
            f64::from(width) / 2.0,
            f64::from(height) / 2.0,
        ))
        .then_scale_non_uniform(f64::from(width_scale), f64::from(height_scale))
        .then_translate(vello_cpu::kurbo::Vec2::new(
            f64::from(bounds.x),
            f64::from(bounds.y),
        ))
        .then_scale(f64::from(scale_factor));

        let quality = match image.filter_method {
            raster::FilterMethod::Linear => vello_cpu::peniko::ImageQuality::Medium,
            raster::FilterMethod::Nearest => vello_cpu::peniko::ImageQuality::Low,
        };

        renderer.set_paint(vello_cpu::peniko::Brush::Image(
            vello_cpu::peniko::ImageBrush {
                image: vello_cpu::ImageSource::Pixmap(pixmap),
                sampler: vello_cpu::peniko::ImageSampler::new()
                    .with_quality(quality)
                    .with_alpha(image.opacity),
            },
        ));

        renderer.set_transform(transform);

        renderer.fill_rect(&crate::into_rect(Rectangle {
            x: 0.0,
            y: 0.0,
            width,
            height,
        }));

        renderer.reset_transform();
    }

    pub fn trim_cache(&mut self) {
        self.cache.borrow_mut().trim();
    }
}

#[derive(Debug, Default)]
struct Cache {
    entries: FxHashMap<raster::Id, Option<Entry>>,
    hits: FxHashSet<raster::Id>,
}

impl Cache {
    pub fn allocate(
        &mut self,
        handle: &raster::Handle,
    ) -> Result<Arc<vello_cpu::Pixmap>, raster::Error> {
        let id = handle.id();

        if let hash_map::Entry::Vacant(entry) = self.entries.entry(id) {
            let image = match graphics::image::load(handle) {
                Ok(image) => image,
                Err(error) => {
                    // 同一张图只会走到这里一次（之后命中的是 cache 里的 None），
                    // 正好在 /tmp/aqua-shell.log 里点出「是哪张图」。
                    eprintln!(
                        "[vello] 图片解码失败，跳过绘制：{}（{error}）",
                        describe(handle)
                    );
                    let _ = entry.insert(None);

                    return Err(error);
                }
            };

            if image.width() == 0 || image.height() == 0 {
                return Err(raster::Error::Empty);
            }

            // `vello_cpu::Pixmap` 的宽高是 u16：超过 65535 的图会被截断，
            // 后面 `set_pixel` 直接越界 panic（大扫描件 / 全景图会踩到）。
            if image.width() > u32::from(u16::MAX) || image.height() > u32::from(u16::MAX) {
                eprintln!(
                    "[vello] 图片尺寸超出上限（{}x{}），跳过绘制：{}",
                    image.width(),
                    image.height(),
                    describe(handle)
                );
                let _ = entry.insert(None);

                return Err(raster::Error::Invalid(Arc::new(std::io::Error::other(
                    "image dimension exceeds 65535",
                ))));
            }

            let mut buffer = vello_cpu::Pixmap::new(image.width() as u16, image.height() as u16);

            for (i, pixel) in image.pixels().enumerate() {
                let [r, g, b, a] = pixel.0;

                let x = (i as u32 % image.width()) as u16;
                let y = (i as u32 / image.width()) as u16;

                let color = crate::into_color(Color::from_rgba8(r, g, b, f32::from(a) / 255.0))
                    .premultiply()
                    .to_rgba8();

                buffer.set_pixel(x, y, color);
            }

            let _ = entry.insert(Some(Entry {
                width: image.width(),
                height: image.height(),
                pixels: Arc::new(buffer),
            }));
        }

        let _ = self.hits.insert(id);

        // 解码失败过的图在 cache 里留下的是 None：这里返回错误，让 `draw()` 跳过
        // 这一张，而不是把整个进程打崩。
        //
        // 以前这里是 `.expect("Image should be allocated")`：某张图（SVG、HEIC、
        // 拖进来的 PDF、路径暂时读不到的文件）第一次解码失败后，下一帧再画同一个
        // id 就 panic，外壳进程（exit=101）直接退出，表现成「应用黑屏闪退」。
        self.entries
            .get(&id)
            .and_then(Option::as_ref)
            .map(|entry| entry.pixels.clone())
            .ok_or(raster::Error::Empty)
    }

    fn trim(&mut self) {
        self.entries.retain(|key, _| self.hits.contains(key));
        self.hits.clear();
    }
}

#[derive(Debug)]
struct Entry {
    width: u32,
    height: u32,
    pixels: Arc<vello_cpu::Pixmap>,
}

/// 解码失败日志用的「这是哪张图」：路径句柄给路径，其余给句柄 id。
fn describe(handle: &raster::Handle) -> String {
    match handle {
        raster::Handle::Path(_, path) => path.display().to_string(),
        raster::Handle::Bytes(id, bytes) => format!("bytes id={id:?} {}B", bytes.len()),
        raster::Handle::Rgba {
            id, width, height, ..
        } => format!("rgba id={id:?} {width}x{height}"),
    }
}
