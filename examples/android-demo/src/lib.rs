//! A Miuix component gallery for Android.
//!
//! The page puts every Miuix-styled widget in one scrollable phone view:
//! buttons, inputs, selection controls, sliders, data views, feedback,
//! surfaces, media and layout widgets.

use iced::widget::{
    button, checkbox, column, combo_box, container, markdown, pane_grid, pick_list, popover,
    progress_bar, qr_code, radio, row, rule, scrollable, slider, space, svg, table, text,
    text_editor, text_input, toggler, tooltip, vertical_slider, Widget,
};
use iced::{
    Background, Center, Color, Element, Fill, Font, Length, Padding, Task, Theme,
};

/// Android does not expose system fonts through `fontdb`, so the application
/// must ship its own. This is a `Noto Sans SC` subset (GB2312 + Latin) that
/// covers everyday Chinese UI copy in ~2 MB.
static NOTO_SANS_SC: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Regular.ttf");

const LANGUAGES: &[&str] = &["简体中文", "English", "日本語"];
const FRUITS: &[&str] = &["Apple", "Banana", "Blueberry", "Cherry", "Mango"];

const ROWS: &[(&str, &str)] = &[
    ("Button", "40px"),
    ("Text input", "56px"),
    ("Toggler", "49×28"),
    ("Slider", "20px"),
    ("Menu", "r12"),
];

const ICON: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#3482FF" stroke-width="1.8" stroke-linecap="round"><path d="M4 12a8 8 0 0 1 14-5.3"/><path d="M18 4v4h-4"/><path d="M20 12a8 8 0 0 1-14 5.3"/><path d="M6 20v-4h4"/></svg>"##;

const MARKDOWN: &str = r#"## Miuix for iced

一页查看 **全部内置组件**：单一主色、柔和容器与大圆角。

> 界面是内容优先的：层级靠留白和圆角，而不是边框。

- **按钮**：40px 胶囊 / 16px 圆角
- **输入**：56px 高 / 聚焦 2px 主色
- **浮层**：菜单 12px / 对话框 32px

[Docs](https://iced.rs)
"#;

type Elm<'a> = Element<'a, Message>;

fn main_font() -> Font {
    Font::new("Noto Sans SC")
}

pub fn run() -> iced::Result {
    iced::application(Demo::new, Demo::update, Demo::view)
        .settings(iced::Settings {
            // GLES is the most portable backend on Android; the emulator
            // exposes a Vulkan adapter without `SHADER_F16` support.
            backend: iced::Backend::Hardware(iced::backend::Api::OpenGL),
            ..iced::Settings::default()
        })
        .title(|_: &Demo| String::from("iced · Miuix Gallery"))
        .theme(Demo::theme)
        .fonts([NOTO_SANS_SC])
        .font(main_font())
        .antialiasing(false)
        .run()
}

struct Demo {
    theme: Theme,

    toggler: bool,
    checkbox_a: bool,
    checkbox_b: bool,
    choice: Option<Choice>,
    slider: f32,
    vertical_slider: f32,

    name: String,
    search: String,
    editor: text_editor::Content,

    fruits: combo_box::State<String>,
    fruit: Option<String>,
    languages: Vec<String>,
    language: Option<String>,

    panes: pane_grid::State<&'static str>,
    qr: qr_code::Data,
    markdown: markdown::Content,

    popover_open: bool,
    last_action: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Compact,
    Regular,
    Comfortable,
}

#[derive(Debug, Clone)]
enum Message {
    SetLight,
    SetDark,
    Action(&'static str),
    Toggle(bool),
    CheckA(bool),
    CheckB(bool),
    Radio(Choice),
    Slider(f32),
    VerticalSlider(f32),
    Name(String),
    Search(String),
    Edit(text_editor::Action),
    Fruit(String),
    Language(String),
    Link(markdown::Uri),
    TogglePopover,
    ClosePopover,
}

impl Demo {
    fn new() -> Self {
        let (mut panes, main) = pane_grid::State::new("Editor");
        let _ = panes.split(pane_grid::Axis::Vertical, main, "Inspector");

        Self {
            theme: Theme::MiuixLight,

            toggler: true,
            checkbox_a: true,
            checkbox_b: false,
            choice: Some(Choice::Regular),
            slider: 0.62,
            vertical_slider: 0.35,

            name: String::from("Miuix 组件"),
            search: String::new(),
            editor: text_editor::Content::with_text(
                "这是一段可编辑文本。\n所有组件的状态都会即时更新。",
            ),

            fruits: combo_box::State::new(
                FRUITS.iter().map(|fruit| (*fruit).to_owned()).collect(),
            ),
            fruit: Some(String::from("Blueberry")),
            languages: LANGUAGES
                .iter()
                .map(|language| (*language).to_owned())
                .collect(),
            language: Some(String::from("简体中文")),

            panes,
            qr: qr_code::Data::new("https://iced.rs").expect("valid QR data"),
            markdown: markdown::Content::parse(MARKDOWN),

            popover_open: false,
            last_action: String::from("尚未操作"),
        }
    }

    fn theme(&self) -> Theme {
        self.theme.clone()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetLight => self.theme = Theme::MiuixLight,
            Message::SetDark => self.theme = Theme::MiuixDark,
            Message::Action(label) => self.last_action = label.to_owned(),
            Message::Toggle(value) => self.toggler = value,
            Message::CheckA(value) => self.checkbox_a = value,
            Message::CheckB(value) => self.checkbox_b = value,
            Message::Radio(choice) => self.choice = Some(choice),
            Message::Slider(value) => self.slider = value,
            Message::VerticalSlider(value) => self.vertical_slider = value,
            Message::Name(value) => self.name = value,
            Message::Search(value) => self.search = value,
            Message::Edit(action) => self.editor.perform(action),
            Message::Fruit(value) => self.fruit = Some(value),
            Message::Language(value) => self.language = Some(value),
            Message::Link(url) => self.last_action = format!("Markdown 链接：{url}"),
            Message::TogglePopover => self.popover_open = !self.popover_open,
            Message::ClosePopover => self.popover_open = false,
        }

        Task::none()
    }

    fn view(&self) -> Elm<'_> {
        let tokens = *self.theme.miuix().expect("Miuix theme");

        let header = column![
            text("Miuix 组件总览").size(28),
            text("一页看全按钮、输入、选择、数据、媒体与布局")
                .size(13)
                .color(tokens.text_summary),
            row![
                theme_button("Light", !tokens.is_dark, Message::SetLight),
                theme_button("Dark", tokens.is_dark, Message::SetDark),
            ]
            .spacing(8),
        ]
        .spacing(10);

        let buttons = row![
            button(text("Primary").size(13))
                .style(button::primary)
                .padding([10, 16])
                .on_press(Message::Action("Primary 按钮")),
            button(text("Secondary").size(13))
                .style(button::secondary)
                .padding([10, 16])
                .on_press(Message::Action("Secondary 按钮")),
            button(text("Success").size(13))
                .style(button::success)
                .padding([10, 16])
                .on_press(Message::Action("Success 按钮")),
            button(text("Warning").size(13))
                .style(button::warning)
                .padding([10, 16])
                .on_press(Message::Action("Warning 按钮")),
            button(text("Danger").size(13))
                .style(button::danger)
                .padding([10, 16])
                .on_press(Message::Action("Danger 按钮")),
            button(text("Text").size(13))
                .style(button::text)
                .padding([10, 16])
                .on_press(Message::Action("Text 按钮")),
            button(text("Subtle").size(13))
                .style(button::subtle)
                .padding([10, 16])
                .on_press(Message::Action("Subtle 按钮")),
            button(text("Disabled").size(13))
                .style(button::primary)
                .padding([10, 16]),
        ]
        .spacing(8)
        .wrap();

        let buttons_card = card(
            "BUTTONS",
            "按钮 · primary / secondary / success / warning / danger / text / subtle / disabled",
            buttons,
            &tokens,
        );

        let inputs = column![
            field(
                "Text input",
                text_input("请输入名称…", &self.name)
                    .on_input(Message::Name)
                    .width(Fill)
            ),
            field(
                "Search",
                text_input("搜索组件…", &self.search)
                    .on_input(Message::Search)
                    .width(Fill)
            ),
            field(
                "Text editor",
                text_editor(&self.editor)
                    .placeholder("写点什么…")
                    .height(110)
                    .on_action(Message::Edit)
            ),
            field(
                "Pick list / Menu",
                pick_list(
                    self.language.clone(),
                    self.languages.as_slice(),
                    |language: &String| language.clone(),
                )
                .on_select(Message::Language)
                .width(Fill)
            ),
            field(
                "Combo box",
                combo_box(
                    &self.fruits,
                    "选择水果…",
                    self.fruit.as_ref(),
                    Message::Fruit,
                )
                .width(Fill)
            ),
        ]
        .spacing(14);

        let inputs_card = card(
            "INPUTS",
            "输入 · TextInput / TextEditor / PickList / ComboBox",
            inputs,
            &tokens,
        );

        let checks = column![
            text("Checkbox").size(12).color(tokens.text_summary),
            checkbox(self.checkbox_a)
                .label("同步设置")
                .on_toggle(Message::CheckA),
            checkbox(self.checkbox_b)
                .label("减少动画")
                .on_toggle(Message::CheckB),
            checkbox(false).label("禁用状态"),
        ]
        .spacing(10);

        let radios = column![
            text("Radio").size(12).color(tokens.text_summary),
            radio("紧凑", Choice::Compact, self.choice, Message::Radio),
            radio("常规", Choice::Regular, self.choice, Message::Radio),
            radio(
                "舒适",
                Choice::Comfortable,
                self.choice,
                Message::Radio
            ),
        ]
        .spacing(10);

        let togglers = column![
            text("Toggler").size(12).color(tokens.text_summary),
            toggler(self.toggler)
                .label("启用开关")
                .on_toggle(Message::Toggle),
            toggler(false).label("禁用状态"),
        ]
        .spacing(12);

        let selection = column![
            checks,
            rule::horizontal(1),
            radios,
            rule::horizontal(1),
            togglers
        ]
        .spacing(14);

        let selection_card = card(
            "SELECTION",
            "选择 · Checkbox / Radio / Toggler",
            selection,
            &tokens,
        );

        let sliders = column![
            field(
                "Slider",
                slider(0.0..=1.0, self.slider, Message::Slider).step(0.01)
            ),
            field(
                "Vertical slider",
                container(
                    vertical_slider(0.0..=1.0, self.vertical_slider, Message::VerticalSlider)
                        .step(0.01)
                        .height(96)
                )
                .height(96)
            ),
        ]
        .spacing(14);

        let sliders_card = card(
            "SLIDERS",
            "滑动 · Slider / VerticalSlider",
            sliders,
            &tokens,
        );

        let data_table = table(
            [
                table::column(text("组件").size(12), |row: &(&str, &str)| text(row.0)),
                table::column(text("规格").size(12), |row: &(&str, &str)| text(row.1)),
            ],
            ROWS,
        )
        .padding_x(4)
        .padding_y(12)
        .separator_y(1);

        let mini_list = container(
            scrollable(
                (0..12).fold(column![].spacing(2), |column, index| {
                    column.push(list_row(
                        format!("列表项 {index:02}"),
                        "触摸滚动查看",
                        &tokens,
                    ))
                }),
            )
            .height(150)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new()
                    .width(4)
                    .scroller_width(4)
                    .margin(2),
            )),
        )
        .height(150);

        let data = column![
            data_table,
            rule::horizontal(1),
            text("Scrollable").size(12).color(tokens.text_summary),
            mini_list
        ]
        .spacing(12);

        let data_card = card(
            "DATA",
            "数据 · Table / List / Scrollable",
            data,
            &tokens,
        );

        let feedback = column![
            row![
                text("Primary").size(12).color(tokens.text_summary).width(64),
                progress_bar(0.0..=1.0, self.slider).style(progress_bar::primary),
            ]
            .spacing(10)
            .align_y(Center),
            row![
                text("Success").size(12).color(tokens.text_summary).width(64),
                progress_bar(0.0..=1.0, 0.78).style(progress_bar::success),
            ]
            .spacing(10)
            .align_y(Center),
            row![
                text("Warning").size(12).color(tokens.text_summary).width(64),
                progress_bar(0.0..=1.0, 0.42).style(progress_bar::warning),
            ]
            .spacing(10)
            .align_y(Center),
            rule::horizontal(1),
            row![
                tag("Capsule", tokens.tertiary_container, tokens.on_tertiary_container),
                tag("Neutral", tokens.surface_container, tokens.text_secondary),
                tag("Danger", tokens.error, tokens.on_primary),
            ]
            .spacing(8)
            .wrap(),
        ]
        .spacing(14);

        let feedback_card = card(
            "FEEDBACK",
            "反馈 · ProgressBar / Rule / Tag",
            feedback,
            &tokens,
        );

        let surfaces = column![
            surface("Card", "16px 圆角 · elevation", container::card),
            surface("Dialog", "32px 圆角 · scrim", container::dialog),
            surface("Sheet", "28px 顶部圆角", container::sheet),
            surface("Tooltip", "反色表面", container::tooltip),
            surface("Bordered", "1px 描边容器", container::bordered_box),
        ]
        .spacing(10);

        let surfaces_card = card(
            "CONTAINERS",
            "容器 · Card / Dialog / Sheet / Tooltip / Bordered",
            surfaces,
            &tokens,
        );

        let qr = qr_code(&self.qr).cell_size(4);
        let icon = svg(svg::Handle::from_memory(ICON))
            .width(42)
            .height(42);

        let media_row = row![
            column![
                text("QRCode").size(11).color(tokens.text_summary),
                qr,
            ]
            .spacing(6)
            .align_x(Center),
            column![
                text("SVG").size(11).color(tokens.text_summary),
                icon,
            ]
            .spacing(6)
            .align_x(Center),
        ]
        .spacing(28)
        .align_y(Center);

        let markdown_view = markdown::view(
            self.markdown.items(),
            markdown::Settings::with_text_size(14),
            self.theme.clone(),
        )
        .map(Message::Link);

        let media = column![
            media_row,
            rule::horizontal(1),
            markdown_view
        ]
        .spacing(14);

        let media_card = card(
            "MEDIA",
            "媒体 · QRCode / SVG / Markdown",
            media,
            &tokens,
        );

        let panes = pane_grid::PaneGrid::new(&self.panes, |_pane, name, _maximized| {
            pane_grid::Content::new(
                container(
                    column![
                        text("Pane").size(11).color(tokens.text_summary),
                        text(*name).size(14),
                    ]
                    .spacing(4),
                )
                .padding(14)
                .width(Fill),
            )
        })
        .spacing(6)
        .width(Fill)
        .height(170);

        let popover_widget = popover(
            button(text("打开 Popover").size(13))
                .style(button::secondary)
                .on_press(Message::TogglePopover),
            self.popover_open.then(|| {
                container(
                    column![
                        text("Popover").size(14),
                        text("浮层内容保持打开，点击外部关闭。")
                            .size(12)
                            .color(tokens.text_summary),
                    ]
                    .spacing(4),
                )
                .padding(14)
                .style(container::popover)
            }),
        )
        .position(popover::Position::Bottom)
        .gap(8)
        .on_close(Message::ClosePopover);

        let hint = tooltip(
            button(text("Tooltip").size(13))
                .style(button::secondary)
                .on_press(Message::Action("Tooltip 按钮")),
            container(text("这是 Miuix 提示浮层").size(12))
                .padding(10)
                .style(container::tooltip),
        )
        .gap(8);

        let layout = column![
            panes,
            rule::horizontal(1),
            row![popover_widget, hint].spacing(14).align_y(Center),
        ]
        .spacing(14);

        let layout_card = card(
            "LAYOUT",
            "布局 · PaneGrid / Popover / Tooltip",
            layout,
            &tokens,
        );

        let footer = text(format!("最近操作：{}", self.last_action))
            .size(12)
            .color(tokens.text_variant);

        let content = column![
            header,
            buttons_card,
            inputs_card,
            selection_card,
            sliders_card,
            data_card,
            feedback_card,
            surfaces_card,
            media_card,
            layout_card,
            footer,
        ]
        .spacing(16)
        .width(Fill);

        let insets = safe_area();

        container(
            scrollable(content)
                .height(Length::Fill)
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new()
                        .width(4)
                        .scroller_width(4)
                        .margin(2),
                )),
        )
        .width(Fill)
        .height(Fill)
        .padding(Padding {
            top: 18.0 + insets.top,
            right: 16.0 + insets.right,
            bottom: 24.0 + insets.bottom,
            left: 16.0 + insets.left,
        })
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(tokens.background)),
            ..container::Style::default()
        })
        .boxed()
    }
}

fn theme_button<'a>(label: &'a str, active: bool, message: Message) -> Elm<'a> {
    button(text(label).size(13))
        .padding([8, 14])
        .style(move |theme: &Theme, status| {
            if active {
                button::primary(theme, status)
            } else {
                button::secondary(theme, status)
            }
        })
        .on_press(message)
        .boxed()
}

fn field<'a, W>(label: &'a str, content: W) -> Elm<'a>
where
    W: Widget<Message, Theme, iced::Renderer> + 'a,
{
    let label = text(label).size(12);
    let content: Elm<'a> = content.boxed();

    column![label, content].spacing(8).width(Fill).boxed()
}

fn card<'a, W>(
    title: &'a str,
    subtitle: &'a str,
    content: W,
    tokens: &iced::theme::miuix::Tokens,
) -> Elm<'a>
where
    W: Widget<Message, Theme, iced::Renderer> + 'a,
{
    let title = text(title).size(11).color(tokens.text_variant);
    let subtitle = text(subtitle).size(12).color(tokens.text_summary);
    let content: Elm<'a> = content.boxed();

    container(column![column![title, subtitle].spacing(4), content].spacing(16))
        .padding(18)
        .width(Fill)
        .style(container::card)
        .boxed()
}

fn list_row<'a>(
    name: String,
    value: &'a str,
    tokens: &iced::theme::miuix::Tokens,
) -> Elm<'a> {
    container(
        row![
            text(name).size(13),
            space().width(Fill),
            text(value).size(11).color(tokens.text_summary),
        ]
        .align_y(Center),
    )
    .padding([9, 2])
    .width(Fill)
    .boxed()
}

fn surface<'a>(
    title: &'a str,
    subtitle: &'a str,
    style: fn(&Theme) -> container::Style,
) -> Elm<'a> {
    container(
        column![
            text(title).size(14),
            text(subtitle).size(11),
        ]
        .spacing(3),
    )
    .padding(14)
    .width(Fill)
    .height(78)
    .style(style)
    .boxed()
}

fn tag<'a>(label: &'a str, background: Color, text_color: Color) -> Elm<'a> {
    container(text(label).size(12).color(text_color))
        .padding(Padding::from([6, 12]))
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(background)),
            border: iced::border::rounded(999.0),
            ..container::Style::default()
        })
        .boxed()
}

/// The window insets occupied by the system UI, in logical pixels.
///
/// The application draws edge-to-edge on Android, so the content must stay
/// out of the status bar, the display cutout and the navigation bar.
fn safe_area() -> Padding {
    #[cfg(target_os = "android")]
    {
        iced_winit::android::safe_area().padding()
    }

    #[cfg(not(target_os = "android"))]
    {
        Padding::default()
    }
}

#[cfg(target_os = "android")]
mod android_entry {
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

    struct FileLogger;

    impl log::Log for FileLogger {
        fn enabled(&self, metadata: &log::Metadata) -> bool {
            metadata.level() <= log::Level::Info
        }

        fn log(&self, record: &log::Record) {
            log_line(&format!(
                "[{}] {}: {}",
                record.level(),
                record.target(),
                record.args()
            ));
        }

        fn flush(&self) {}
    }

    static LOGGER: FileLogger = FileLogger;

    #[unsafe(no_mangle)]
    #[allow(improper_ctypes_definitions)]
    pub extern "C" fn android_main(
        app: iced_winit::winit::platform::android::activity::AndroidApp,
    ) {
        if let Some(dir) = app.internal_data_path() {
            let _ = LOG_PATH.set(dir.join("iced-demo.log"));
        }

        std::panic::set_hook(Box::new(|info| {
            let backtrace = std::backtrace::Backtrace::force_capture();

            log_line(&format!("PANIC: {info}\n{backtrace}"));
        }));

        let _ = log::set_logger(&LOGGER);
        log::set_max_level(log::LevelFilter::Info);

        log_line("android_main: start");

        iced_winit::android::set_app(app);

        // Draw behind the status bar and the navigation bar, like a modern
        // Android app; `safe_area` tells the UI how much space they take.
        iced_winit::android::set_edge_to_edge(true);

        match super::run() {
            Ok(()) => {
                log_line("run exited: Ok");
                std::process::exit(0);
            }
            Err(error) => {
                log_line(&format!("run exited: {error:?}"));
                std::process::exit(1);
            }
        }
    }

    fn log_line(message: &str) {
        if let Some(path) = LOG_PATH.get() {
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(file, "{message}");
            }
        }

        eprintln!("{message}");
    }
}
