//! A windowing shell for Iced, on top of [`winit`].
//!
//! ![The native path of the Iced ecosystem](https://github.com/iced-rs/iced/blob/0525d76ff94e828b7b21634fa94a747022001c83/docs/graphs/native.png?raw=true)
//!
//! `iced_winit` offers some convenient abstractions on top of [`iced_runtime`]
//! to quickstart development when using [`winit`].
//!
//! It exposes a renderer-agnostic [`Program`] trait that can be implemented
//! and then run with a simple call. The use of this trait is optional.
//!
//! Additionally, a [`conversion`] module is available for users that decide to
//! implement a custom event loop.
//!
//! [`iced_runtime`]: https://github.com/iced-rs/iced/tree/master/runtime
//! [`winit`]: https://github.com/rust-windowing/winit
//! [`conversion`]: crate::conversion
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/iced-rs/iced/9ab6923e943f784985e9ef9ca28b10278297225d/docs/logo.svg"
)]
#![cfg_attr(docsrs, feature(doc_cfg))]
pub use iced_debug as debug;
pub use iced_program as program;
pub use iced_runtime as runtime;
pub use program::core;
pub use program::graphics;
pub use runtime::futures;
pub use winit;

pub mod clipboard;
pub mod conversion;

mod error;
mod proxy;
mod window;

pub use clipboard::Clipboard;
pub use error::Error;
pub use proxy::Proxy;

/// Android integration for `iced_winit`.
///
/// `winit` requires the `AndroidApp` handle that `android_main` receives
/// in order to build an event loop. Store it with `set_app` before running
/// an Iced application.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
pub mod android {
    use std::sync::RwLock;
    use std::sync::atomic::{AtomicBool, Ordering};

    use winit::platform::android::activity::AndroidApp;

    static APP: RwLock<Option<AndroidApp>> = RwLock::new(None);

    /// The last window insets queried from the system, cached so that
    /// [`safe_area`] can be called from `view` without paying for a JNI
    /// round-trip on every frame.
    static SAFE_AREA: RwLock<Option<SafeArea>> = RwLock::new(None);

    /// Whether the application asked to draw behind the system bars.
    static EDGE_TO_EDGE: AtomicBool = AtomicBool::new(false);

    /// Whether the edge-to-edge layout has already been applied to the
    /// activity, which only needs to happen once.
    static EDGE_TO_EDGE_APPLIED: AtomicBool = AtomicBool::new(false);

    /// The area of the screen covered by the system UI — status bar, navigation
    /// bar, display cutout — in logical pixels.
    ///
    /// A mobile application that draws edge-to-edge must keep its interactive
    /// content inside this area, or the clock, the notch and the gesture bar
    /// will overlap it.
    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    pub struct SafeArea {
        /// The space taken by the status bar and the display cutout
        pub top: f32,
        /// The space taken by the display cutout on the right edge
        pub right: f32,
        /// The space taken by the navigation bar or the gesture bar
        pub bottom: f32,
        /// The space taken by the display cutout on the left edge
        pub left: f32,
    }

    impl SafeArea {
        /// No inset at all.
        pub const ZERO: Self = Self {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        };

        /// Whether the system UI does not cover the window at all.
        pub fn is_zero(&self) -> bool {
            *self == Self::ZERO
        }

        /// The safe area as a [`core::Padding`], ready to be applied to a
        /// container.
        pub fn padding(self) -> crate::core::Padding {
            crate::core::Padding {
                top: self.top,
                right: self.right,
                bottom: self.bottom,
                left: self.left,
            }
        }
    }

    /// Stores the [`AndroidApp`] handle for the upcoming event loop.
    ///
    /// Must be called at the start of `android_main`.
    pub fn set_app(app: AndroidApp) {
        *APP.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(app);
    }

    /// Returns the stored [`AndroidApp`] handle, if any.
    pub fn app() -> Option<AndroidApp> {
        APP.read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Enables or disables drawing behind the system bars.
    ///
    /// Disabled by default, matching the behavior of a plain `NativeActivity`.
    /// When enabled, [`safe_area`] reports the space taken by the status bar,
    /// the navigation bar and the display cutout, which the application must
    /// keep its content out of.
    ///
    /// Must be called before `iced_winit::run` (usually at the start of
    /// `android_main`).
    pub fn set_edge_to_edge(enabled: bool) {
        EDGE_TO_EDGE.store(enabled, Ordering::Relaxed);
    }

    /// Returns the area covered by the system UI, in logical pixels.
    ///
    /// The value is cached and refreshed when the window is resized, rotated
    /// or resumed, so it is cheap enough to call from `view`.
    ///
    /// Returns [`SafeArea::ZERO`] outside Android or before the native window
    /// exists.
    pub fn safe_area() -> SafeArea {
        if let Some(area) = *SAFE_AREA
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
        {
            return area;
        }

        let Some(area) = query_safe_area() else {
            return SafeArea::ZERO;
        };

        *SAFE_AREA
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(area);

        area
    }

    /// Forgets the cached [`safe_area`], so that the next call queries the
    /// system again. Called automatically when the window changes size.
    pub fn invalidate_safe_area() {
        *SAFE_AREA
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
    }

    /// Applies the edge-to-edge layout to the activity, if it was requested
    /// with [`set_edge_to_edge`].
    pub(crate) fn apply_edge_to_edge() {
        if !EDGE_TO_EDGE.load(Ordering::Relaxed)
            || EDGE_TO_EDGE_APPLIED.swap(true, Ordering::Relaxed)
        {
            return;
        }

        let _ = with_activity(|env, activity, sdk| {
            let window = env
                .call_method(
                    activity,
                    jni::jni_str!("getWindow"),
                    jni::jni_sig!("()Landroid/view/Window;"),
                    &[],
                )
                .ok()?
                .l()
                .ok()?;

            // Transparent system bars, so that the application's own colors
            // show through
            let _ = env.call_method(
                &window,
                jni::jni_str!("setStatusBarColor"),
                jni::jni_sig!("(I)V"),
                &[jni::objects::JValue::Int(0)],
            );

            let _ = env.call_method(
                &window,
                jni::jni_str!("setNavigationBarColor"),
                jni::jni_sig!("(I)V"),
                &[jni::objects::JValue::Int(0)],
            );

            if sdk >= 29 {
                let _ = env.call_method(
                    &window,
                    jni::jni_str!("setNavigationBarContrastEnforced"),
                    jni::jni_sig!("(Z)V"),
                    &[jni::objects::JValue::Bool(false)],
                );
            }

            if sdk >= 30 {
                let _ = env.call_method(
                    &window,
                    jni::jni_str!("setDecorFitsSystemWindows"),
                    jni::jni_sig!("(Z)V"),
                    &[jni::objects::JValue::Bool(false)],
                );
            } else {
                let decor = env
                    .call_method(
                        &window,
                        jni::jni_str!("getDecorView"),
                        jni::jni_sig!("()Landroid/view/View;"),
                        &[],
                    )
                    .ok()?
                    .l()
                    .ok()?;

                // SYSTEM_UI_FLAG_LAYOUT_STABLE
                // | SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                // | SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                let _ = env.call_method(
                    &decor,
                    jni::jni_str!("setSystemUiVisibility"),
                    jni::jni_sig!("(I)V"),
                    &[jni::objects::JValue::Int(0x700)],
                );
            }

            Some(())
        });
    }

    fn query_safe_area() -> Option<SafeArea> {
        with_activity(|env, activity, sdk| {
            let window = env
                .call_method(
                    activity,
                    jni::jni_str!("getWindow"),
                    jni::jni_sig!("()Landroid/view/Window;"),
                    &[],
                )
                .ok()?
                .l()
                .ok()?;

            let decor = env
                .call_method(
                    &window,
                    jni::jni_str!("getDecorView"),
                    jni::jni_sig!("()Landroid/view/View;"),
                    &[],
                )
                .ok()?
                .l()
                .ok()?;

            let insets = env
                .call_method(
                    &decor,
                    jni::jni_str!("getRootWindowInsets"),
                    jni::jni_sig!("()Landroid/view/WindowInsets;"),
                    &[],
                )
                .ok()?
                .l()
                .ok()?;

            // The window is not attached to the activity yet: the insets are
            // not known, and the value must not be cached
            if insets.is_null() {
                return None;
            }

            let (left, top, right, bottom) = if sdk >= 30 {
                // WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout()
                // statusBars | navigationBars | captionBar | displayCutout
            let mask = 1 | 2 | 4 | 128;

                let bars = env
                    .call_method(
                        &insets,
                        jni::jni_str!("getInsets"),
                        jni::jni_sig!("(I)Landroid/graphics/Insets;"),
                        &[jni::objects::JValue::Int(mask)],
                    )
                    .ok()?
                    .l()
                    .ok()?;

                let left = env
                    .get_field(&bars, jni::jni_str!("left"), jni::jni_sig!("I"))
                    .ok()
                    .and_then(|value| value.i().ok())
                    .unwrap_or(0);

                let top = env
                    .get_field(&bars, jni::jni_str!("top"), jni::jni_sig!("I"))
                    .ok()
                    .and_then(|value| value.i().ok())
                    .unwrap_or(0);

                let right = env
                    .get_field(&bars, jni::jni_str!("right"), jni::jni_sig!("I"))
                    .ok()
                    .and_then(|value| value.i().ok())
                    .unwrap_or(0);

                let bottom = env
                    .get_field(&bars, jni::jni_str!("bottom"), jni::jni_sig!("I"))
                    .ok()
                    .and_then(|value| value.i().ok())
                    .unwrap_or(0);

                (left, top, right, bottom)
            } else {
                let left = env
                    .call_method(
                        &insets,
                        jni::jni_str!("getSystemWindowInsetLeft"),
                        jni::jni_sig!("()I"),
                        &[],
                    )
                    .ok()
                    .and_then(|value| value.i().ok())
                    .unwrap_or(0);

                let top = env
                    .call_method(
                        &insets,
                        jni::jni_str!("getSystemWindowInsetTop"),
                        jni::jni_sig!("()I"),
                        &[],
                    )
                    .ok()
                    .and_then(|value| value.i().ok())
                    .unwrap_or(0);

                let right = env
                    .call_method(
                        &insets,
                        jni::jni_str!("getSystemWindowInsetRight"),
                        jni::jni_sig!("()I"),
                        &[],
                    )
                    .ok()
                    .and_then(|value| value.i().ok())
                    .unwrap_or(0);

                let bottom = env
                    .call_method(
                        &insets,
                        jni::jni_str!("getSystemWindowInsetBottom"),
                        jni::jni_sig!("()I"),
                        &[],
                    )
                    .ok()
                    .and_then(|value| value.i().ok())
                    .unwrap_or(0);

                (left, top, right, bottom)
            };

            let density = self::app()
                .and_then(|app| app.config().density())
                .unwrap_or(160)
                .max(1) as f32;

            let scale = density / 160.0;

            Some(SafeArea {
                top: top as f32 / scale,
                right: right as f32 / scale,
                bottom: bottom as f32 / scale,
                left: left as f32 / scale,
            })
        })
    }

    /// Runs `f` with a JNI environment and the activity object, if both are
    /// available.
    ///
    /// The thread is attached for the duration of the call and the local
    /// references created by `f` are released when it returns.
    #[allow(unsafe_code)]
    pub(crate) fn with_activity<T>(
        f: impl FnOnce(&mut jni::Env<'_>, &jni::objects::JObject<'_>, i32) -> Option<T>,
    ) -> Option<T> {
        let app = self::app()?;
        let sdk = app.config().sdk_version();

        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };

        vm.attach_current_thread(
            |env| -> std::result::Result<Option<T>, jni::errors::Error> {
                let activity =
                    unsafe { jni::objects::JObject::from_raw(env, app.activity_as_ptr().cast()) };

                Ok(f(env, &activity, sdk))
            },
        )
        .ok()
        .flatten()
    }

    /// Software keyboard (IME) support for Android.
    ///
    /// `NativeActivity` never creates an `InputConnection`, so no soft keyboard
    /// can ever appear for a plain native window. This module bridges the gap:
    /// the application's activity hosts a 1×1 invisible `EditText` whose
    /// `InputConnection` streams text events back to Rust through a socket
    /// pair, and Rust turns them into [`core::Event::InputMethod`] events and
    /// key presses for the focused widget.
    ///
    /// The activity has to cooperate: it must expose `setImeFd(int)`,
    /// `showKeyboard()` and `hideKeyboard()` (see the Android demo for a
    /// reference implementation).
    pub mod ime {
        use std::io::Read;
        use std::os::fd::{FromRawFd, IntoRawFd};
        use std::os::unix::net::UnixStream;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Mutex, OnceLock};

        use crate::core::keyboard;
        use crate::core::{Event, input_method, window};

        /// Delivers an event for the given window, usually by sending it
        /// through the event loop proxy.
        type Sender = Box<dyn Fn(window::Id, Event) + Send + Sync>;

        static SENDER: OnceLock<Sender> = OnceLock::new();
        static WINDOW: Mutex<Option<window::Id>> = Mutex::new(None);

        /// Whether the software keyboard is currently visible, as far as the
        /// runtime knows. The system can hide it behind our back (the back
        /// button), so the activity reports that with a `H` message.
        static SHOWN: AtomicBool = AtomicBool::new(false);

        /// Set when the user dismissed the keyboard themselves. While it is
        /// set, focus changes do not bring the keyboard back: the next touch
        /// does.
        static SUPPRESSED: AtomicBool = AtomicBool::new(false);

        /// Installs the function used to inject events into the event loop.
        ///
        /// Called by [`crate::run`]; applications never need this.
        pub fn set_sender(sender: impl Fn(window::Id, Event) + Send + Sync + 'static) {
            let _ = SENDER.set(Box::new(sender));
        }

        /// Remembers the window that receives the input method events.
        pub fn set_window(id: window::Id) {
            *WINDOW
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(id);
        }

        /// Connects the Rust side to the activity's `EditText`.
        ///
        /// Called by [`crate::run`] once the `AndroidApp` handle is available.
        pub fn attach() {
            let Ok((reader, writer)) = UnixStream::pair() else {
                log::warn!("ime: could not create the socket pair");
                return;
            };

            let fd = writer.into_raw_fd();

            let attached = super::with_activity(|env, activity, _sdk| {
                let _ = env
                    .call_method(
                        activity,
                        jni::jni_str!("setImeFd"),
                        jni::jni_sig!("(I)V"),
                        &[jni::objects::JValue::Int(fd)],
                    )
                    .ok()?;

                Some(())
            })
            .is_some();

            if !attached {
                // The activity did not take ownership of the descriptor.
                drop(unsafe { UnixStream::from_raw_fd(fd) });

                log::warn!("ime: the activity does not accept an IME file descriptor");

                return;
            }

            let _ = std::thread::Builder::new()
                .name(String::from("iced-ime"))
                .spawn(move || listen(reader));
        }

        /// Shows the software keyboard and tells the focused widget that the
        /// input method has been opened.
        ///
        /// Idempotent: while the keyboard is already visible this does
        /// nothing, so it is safe to call on every frame in which a text
        /// widget asks for the input method.
        pub fn show() {
            if SUPPRESSED.load(Ordering::Relaxed) || SHOWN.swap(true, Ordering::Relaxed) {
                return;
            }

            super::invalidate_safe_area();
            call_activity(jni::jni_str!("showKeyboard"));
            dispatch(Event::InputMethod(input_method::Event::Opened));
        }

        /// Hides the software keyboard.
        pub fn hide() {
            if !SHOWN.swap(false, Ordering::Relaxed) {
                return;
            }

            super::invalidate_safe_area();
            call_activity(jni::jni_str!("hideKeyboard"));
            dispatch(Event::InputMethod(input_method::Event::Closed));
        }

        /// Called when the system hid the keyboard on its own (the back
        /// button). Resets the state so that focusing a text widget shows it
        /// again.
        fn hidden_by_system() {
            SUPPRESSED.store(true, Ordering::Relaxed);

            if SHOWN.swap(false, Ordering::Relaxed) {
                super::invalidate_safe_area();
                dispatch(Event::InputMethod(input_method::Event::Closed));
            }
        }

        /// Re-enables the keyboard after the user dismissed it: the next
        /// touch on the window is a new intent to type.
        pub fn resume() {
            SUPPRESSED.store(false, Ordering::Relaxed);
        }

        fn call_activity(name: &jni::strings::JNIStr) {
            let _ = super::with_activity(|env, activity, _sdk| {
                let _ = env
                    .call_method(activity, name, jni::jni_sig!("()V"), &[])
                    .ok()?;

                Some(())
            });
        }

        fn dispatch(event: Event) {
            let window = *WINDOW
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());

            let (Some(window), Some(sender)) = (window, SENDER.get()) else {
                return;
            };

            sender(window, event);
        }

        /// Reads length-prefixed messages from the activity.
        ///
        /// Wire format, written with a `DataOutputStream`:
        ///
        /// | tag | payload | meaning                       |
        /// |-----|---------|-------------------------------|
        /// | `C` | text    | commit text                   |
        /// | `P` | text    | composing (preedit) text      |
        /// | `F` | —       | composing finished            |
        /// | `D` | count   | delete `count` characters     |
        /// | `K` | keycode | key press (13 = enter)        |
        /// | `H` | —       | keyboard hidden by the user   |
        /// | `B` | —       | back button pressed           |
        fn listen(mut reader: UnixStream) {
            let mut tag = [0u8; 1];
            let mut length = [0u8; 4];

            loop {
                if reader.read_exact(&mut tag).is_err() {
                    break;
                }

                if reader.read_exact(&mut length).is_err() {
                    break;
                }

                let length = u32::from_be_bytes(length) as usize;

                if length > 1 << 20 {
                    log::warn!("ime: dropping an oversized message ({length} bytes)");
                    break;
                }

                let mut payload = vec![0u8; length];

                if reader.read_exact(&mut payload).is_err() {
                    break;
                }

                let text = String::from_utf8_lossy(&payload).into_owned();

                match tag[0] {
                    b'C' => {
                        // An empty preedit first, mirroring what `winit`
                        // reports right before a commit.
                        dispatch(Event::InputMethod(input_method::Event::Preedit(
                            String::new(),
                            None,
                        )));
                        dispatch(Event::InputMethod(input_method::Event::Commit(text)));
                    }
                    b'P' => {
                        dispatch(Event::InputMethod(input_method::Event::Preedit(text, None)));
                    }
                    b'F' => {
                        dispatch(Event::InputMethod(input_method::Event::Preedit(
                            String::new(),
                            None,
                        )));
                    }
                    b'D' => {
                        let count = text.trim().parse::<usize>().unwrap_or(1).min(64);

                        for _ in 0..count {
                            dispatch(backspace());
                        }
                    }
                    b'K' => match text.trim() {
                        "13" => {
                            dispatch(submit());
                        }
                        "8" => dispatch(backspace()),
                        _ => {}
                    },
                    b'H' => hidden_by_system(),
                    b'S' => {
                        SHOWN.store(true, Ordering::Relaxed);
                        // The IME changes the window insets; make sure the
                        // next layout picks the keyboard height up.
                        super::invalidate_safe_area();
                        dispatch(Event::InputMethod(input_method::Event::Opened));
                    }
                    b'B' => {
                        log::info!("ime: back button pressed");
                        dispatch(Event::Window(window::Event::CloseRequested));
                    }
                    _ => {}
                }
            }

            log::info!("ime: the activity closed the input stream");
        }

        fn backspace() -> Event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Backspace),
                modified_key: keyboard::Key::Named(keyboard::key::Named::Backspace),
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::default(),
                text: None,
                repeat: false,
            })
        }

        fn submit() -> Event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Enter),
                modified_key: keyboard::Key::Named(keyboard::key::Named::Enter),
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::default(),
                text: Some("\n".into()),
                repeat: false,
            })
        }
    }
}

use crate::core::backend;
use crate::core::mouse;
use crate::core::renderer;
use crate::core::shell;
use crate::core::theme;
use crate::core::time::{Duration, Instant};
use crate::core::widget::operation::{self, Operation};
use crate::core::{Point, Renderer, Size};
use crate::futures::futures::channel::mpsc;
use crate::futures::futures::channel::oneshot;
use crate::futures::futures::task;
use crate::futures::futures::{Future, StreamExt};
use crate::futures::subscription;
use crate::futures::{Executor, Runtime};
use crate::graphics::{Compositor, Shell, compositor};
use crate::runtime::font;
use crate::runtime::image;
use crate::runtime::system;
use crate::runtime::user_interface::{self, UserInterface};
use crate::runtime::{Action, Task};

use program::Program;

use rustc_hash::FxHashMap;
use std::borrow::Cow;
use std::mem::ManuallyDrop;
use std::slice;
use std::sync::Arc;

/// Runs a [`Program`] with the provided settings.
pub fn run<P>(program: P) -> Result<(), Error>
where
    P: Program + 'static,
    P::Theme: theme::Base,
{
    use winit::event_loop::EventLoop;

    let boot_span = debug::boot();
    let settings = program.settings();
    let window_settings = program.window();

    #[allow(unused_mut)]
    let mut event_loop_builder = EventLoop::<Action<P::Message>>::with_user_event();

    // On Android, `winit` requires the `AndroidApp` handle received by
    // `android_main` in order to build the event loop.
    #[cfg(target_os = "android")]
    {
        use winit::platform::android::EventLoopBuilderExtAndroid;

        let _ = event_loop_builder.with_android_app(
            android::app().expect(
                "`android_main` must call `iced_winit::android::set_app` before running the app",
            ),
        );
    }

    let event_loop = event_loop_builder
        .build()
        .expect("Create event loop");

    let backend_settings = backend::Settings::from(&settings);
    let renderer_settings = renderer::Settings::from(&settings);
    let display_handle = event_loop.owned_display_handle();

    let (proxy, worker) = Proxy::new(event_loop.create_proxy());

    #[cfg(feature = "debug")]
    {
        let proxy = proxy.clone();

        debug::on_hotpatch(move || {
            proxy.send_action(Action::Reload);
        });
    }

    let mut runtime = {
        let executor = P::Executor::new().map_err(Error::ExecutorCreationFailed)?;
        executor.spawn(worker);

        Runtime::new(executor, proxy.clone())
    };

    let (program, task) = runtime.enter(|| program::Instance::new(program));
    let is_daemon = window_settings.is_none();

    let task = if let Some(window_settings) = window_settings {
        let mut task = Some(task);

        let (_id, open) = runtime::window::open(window_settings);

        open.then(move |_| task.take().unwrap_or_else(Task::none))
    } else {
        task
    };

    if let Some(stream) = runtime::task::into_stream(task) {
        runtime.run(stream);
    }

    runtime.track(subscription::into_recipes(
        runtime.enter(|| program.subscription().map(Action::Output)),
    ));

    let (event_sender, event_receiver) = mpsc::unbounded();
    let (control_sender, control_receiver) = mpsc::unbounded();
    let (system_theme_sender, system_theme_receiver) = oneshot::channel();

    let instance: std::pin::Pin<Box<dyn Future<Output = ()>>> = Box::pin(run_instance::<P>(
        program,
        runtime,
        proxy.clone(),
        event_receiver,
        control_sender,
        display_handle,
        is_daemon,
        backend_settings,
        renderer_settings,
        settings.fonts,
        system_theme_receiver,
    ));

    let context = task::Context::from_waker(task::noop_waker_ref());

    struct Runner<Message: 'static> {
        instance: std::pin::Pin<Box<dyn Future<Output = ()>>>,
        context: task::Context<'static>,
        id: Option<String>,
        sender: mpsc::UnboundedSender<Event<Action<Message>>>,
        receiver: mpsc::UnboundedReceiver<Control>,
        error: Option<Error>,
        system_theme: Option<oneshot::Sender<theme::Mode>>,

        #[cfg(target_os = "android")]
        resumed: bool,
        #[cfg(target_os = "android")]
        pending: Vec<Event<Action<Message>>>,

        #[cfg(target_arch = "wasm32")]
        canvas: Option<web_sys::HtmlCanvasElement>,
    }

    let runner = Runner {
        instance,
        context,
        id: settings.id,
        sender: event_sender,
        receiver: control_receiver,
        error: None,
        system_theme: Some(system_theme_sender),

        #[cfg(target_os = "android")]
        resumed: false,
        #[cfg(target_os = "android")]
        pending: Vec::new(),

        #[cfg(target_arch = "wasm32")]
        canvas: None,
    };

    boot_span.finish();

    impl<Message> winit::application::ApplicationHandler<Action<Message>> for Runner<Message> {
        fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
            if let Some(sender) = self.system_theme.take() {
                let _ = sender.send(
                    event_loop
                        .system_theme()
                        .map(conversion::theme_mode)
                        .unwrap_or_default(),
                );
            }

            // On Android, `winit` starts dispatching events (like the initial
            // `Resized`) before `MainEvent::InitWindow` happens; the native
            // window — and therefore the GPU surface — does not exist yet at
            // that point. `Resumed` is emitted once it does, so the runtime is
            // only polled from then on. See `process_event`.
            #[cfg(target_os = "android")]
            {
                // The native window exists from now on: apply the layout the
                // application asked for and forget any insets measured before
                // the window was attached to the activity.
                android::apply_edge_to_edge();
                android::invalidate_safe_area();

                self.resumed = true;

                // Requests emitted before the native window existed (like the
                // runtime opening its first window) are replayed in order.
                for event in std::mem::take(&mut self.pending) {
                    self.process_event(event_loop, event);
                }

                self.process_event(
                    event_loop,
                    Event::EventLoopAwakened(winit::event::Event::Resumed),
                );

                self.process_event(
                    event_loop,
                    Event::EventLoopAwakened(winit::event::Event::AboutToWait),
                );
            }
        }

        fn new_events(
            &mut self,
            event_loop: &winit::event_loop::ActiveEventLoop,
            cause: winit::event::StartCause,
        ) {
            self.process_event(
                event_loop,
                Event::EventLoopAwakened(winit::event::Event::NewEvents(cause)),
            );
        }

        fn window_event(
            &mut self,
            event_loop: &winit::event_loop::ActiveEventLoop,
            window_id: winit::window::WindowId,
            event: winit::event::WindowEvent,
        ) {
            // The system bars may change size when the window is rotated,
            // resized or when the app comes back from the background
            #[cfg(target_os = "android")]
            if matches!(
                &event,
                winit::event::WindowEvent::Resized(_)
                    | winit::event::WindowEvent::ScaleFactorChanged { .. }
            ) {
                android::invalidate_safe_area();
            }

            #[cfg(target_os = "windows")]
            let is_move_or_resize = matches!(
                event,
                winit::event::WindowEvent::Resized(_) | winit::event::WindowEvent::Moved(_)
            );

            self.process_event(
                event_loop,
                Event::EventLoopAwakened(winit::event::Event::WindowEvent { window_id, event }),
            );

            // TODO: Remove when unnecessary
            // On Windows, we emulate an `AboutToWait` event after every `Resized` event
            // since the event loop does not resume during resize interaction.
            // More details: https://github.com/rust-windowing/winit/issues/3272
            #[cfg(target_os = "windows")]
            {
                if is_move_or_resize {
                    self.process_event(
                        event_loop,
                        Event::EventLoopAwakened(winit::event::Event::AboutToWait),
                    );
                }
            }
        }

        fn user_event(
            &mut self,
            event_loop: &winit::event_loop::ActiveEventLoop,
            action: Action<Message>,
        ) {
            self.process_event(
                event_loop,
                Event::EventLoopAwakened(winit::event::Event::UserEvent(action)),
            );
        }

        fn received_url(&mut self, event_loop: &winit::event_loop::ActiveEventLoop, url: String) {
            self.process_event(
                event_loop,
                Event::EventLoopAwakened(winit::event::Event::PlatformSpecific(
                    winit::event::PlatformSpecific::MacOS(winit::event::MacOS::ReceivedUrl(url)),
                )),
            );
        }

        fn about_to_wait(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
            self.process_event(
                event_loop,
                Event::EventLoopAwakened(winit::event::Event::AboutToWait),
            );
        }
    }

    impl<Message> Runner<Message> {
        fn process_event(
            &mut self,
            event_loop: &winit::event_loop::ActiveEventLoop,
            event: Event<Action<Message>>,
        ) {
            if event_loop.exiting() {
                return;
            }

            // Everything that reaches the runtime may create a window and,
            // with it, a GPU surface. On Android that is only possible once
            // `winit` has a native window (`Resumed`), so anything emitted
            // before that is buffered instead of failing to boot the
            // application. See `resumed`.
            #[cfg(target_os = "android")]
            if !self.resumed {
                self.pending.push(event);
                return;
            }

            self.sender.start_send(event).expect("Send event");

            loop {
                let poll = self.instance.as_mut().poll(&mut self.context);

                match poll {
                    task::Poll::Pending => match self.receiver.try_recv() {
                        Ok(control) => match control {
                            Control::ChangeFlow(flow) => {
                                use winit::event_loop::ControlFlow;

                                match (event_loop.control_flow(), flow) {
                                    (
                                        ControlFlow::WaitUntil(current),
                                        ControlFlow::WaitUntil(new),
                                    ) if current > Instant::now() && current < new => {}
                                    (ControlFlow::WaitUntil(current), ControlFlow::Wait)
                                        if current > Instant::now() => {}
                                    _ => {
                                        event_loop.set_control_flow(flow);
                                    }
                                }
                            }
                            Control::CreateWindow {
                                id,
                                settings,
                                title,
                                scale_factor,
                                monitor,
                                on_open,
                            } => {
                                let exit_on_close_request = settings.exit_on_close_request;

                                let visible = settings.visible;

                                #[cfg(target_arch = "wasm32")]
                                let target = settings.platform_specific.target.clone();

                                let window_attributes = conversion::window_attributes(
                                    settings,
                                    &title,
                                    scale_factor,
                                    monitor.or(event_loop.primary_monitor()),
                                    self.id.clone(),
                                )
                                .with_visible(false);

                                #[cfg(target_arch = "wasm32")]
                                let window_attributes = {
                                    use winit::platform::web::WindowAttributesExtWebSys;
                                    window_attributes.with_canvas(self.canvas.take())
                                };

                                log::info!(
                                    "Window attributes for id `{id:#?}`: {window_attributes:#?}"
                                );

                                // On macOS, the `position` in `WindowAttributes` represents the "inner"
                                // position of the window; while on other platforms it's the "outer" position.
                                // We fix the inconsistency on macOS by positioning the window after creation.
                                #[cfg(target_os = "macos")]
                                let mut window_attributes = window_attributes;

                                #[cfg(target_os = "macos")]
                                let position = window_attributes.position.take();

                                let window = event_loop
                                    .create_window(window_attributes)
                                    .expect("Create window");

                                #[cfg(target_os = "macos")]
                                if let Some(position) = position {
                                    window.set_outer_position(position);
                                }

                                #[cfg(target_arch = "wasm32")]
                                {
                                    use winit::platform::web::WindowExtWebSys;

                                    let canvas = window.canvas().expect("Get window canvas");

                                    let _ = canvas.set_attribute(
                                        "style",
                                        "display: block; width: 100%; height: 100%",
                                    );

                                    let window = web_sys::window().unwrap();
                                    let document = window.document().unwrap();
                                    let body = document.body().unwrap();

                                    let target = target.and_then(|target| {
                                        body.query_selector(&format!("#{target}"))
                                            .ok()
                                            .unwrap_or(None)
                                    });

                                    match target {
                                        Some(node) => {
                                            let _ = node.replace_with_with_node_1(&canvas).expect(
                                                &format!("Could not replace #{}", node.id()),
                                            );
                                        }
                                        None => {
                                            let _ = body
                                                .append_child(&canvas)
                                                .expect("Append canvas to HTML body");
                                        }
                                    };
                                }

                                self.process_event(
                                    event_loop,
                                    Event::WindowCreated {
                                        id,
                                        window: Arc::new(window),
                                        exit_on_close_request,
                                        make_visible: visible,
                                        on_open,
                                    },
                                );
                            }
                            Control::Exit => {
                                self.process_event(event_loop, Event::Exit);
                                event_loop.exit();
                                break;
                            }
                            Control::Crash(error) => {
                                self.error = Some(error);
                                event_loop.exit();
                            }
                            Control::SetAutomaticWindowTabbing(_enabled) => {
                                #[cfg(target_os = "macos")]
                                {
                                    use winit::platform::macos::ActiveEventLoopExtMacOS;
                                    event_loop.set_allows_automatic_window_tabbing(_enabled);
                                }
                            }
                        },
                        _ => {
                            break;
                        }
                    },
                    task::Poll::Ready(_) => {
                        event_loop.exit();
                        break;
                    }
                };
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut runner = runner;
        let _ = event_loop.run_app(&mut runner);

        runner.error.map(Err).unwrap_or(Ok(()))
    }

    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        let _ = event_loop.spawn_app(runner);

        Ok(())
    }
}

#[derive(Debug)]
enum Event<Message: 'static> {
    WindowCreated {
        id: window::Id,
        window: Arc<winit::window::Window>,
        exit_on_close_request: bool,
        make_visible: bool,
        on_open: oneshot::Sender<window::Id>,
    },
    EventLoopAwakened(winit::event::Event<Message>),
    Exit,
}

#[derive(Debug)]
enum Control {
    ChangeFlow(winit::event_loop::ControlFlow),
    Exit,
    Crash(Error),
    CreateWindow {
        id: window::Id,
        settings: window::Settings,
        title: String,
        monitor: Option<winit::monitor::MonitorHandle>,
        on_open: oneshot::Sender<window::Id>,
        scale_factor: f32,
    },
    SetAutomaticWindowTabbing(bool),
}

async fn run_instance<P>(
    mut program: program::Instance<P>,
    mut runtime: Runtime<P::Executor, Proxy<P::Message>, Action<P::Message>>,
    mut proxy: Proxy<P::Message>,
    mut event_receiver: mpsc::UnboundedReceiver<Event<Action<P::Message>>>,
    mut control_sender: mpsc::UnboundedSender<Control>,
    display_handle: winit::event_loop::OwnedDisplayHandle,
    is_daemon: bool,
    backend_settings: backend::Settings,
    mut renderer_settings: renderer::Settings,
    default_fonts: Vec<Cow<'static, [u8]>>,
    mut _system_theme: oneshot::Receiver<theme::Mode>,
) where
    P: Program + 'static,
    P::Theme: theme::Base,
{
    use winit::event;
    use winit::event_loop::ControlFlow;

    let mut window_manager = window::Manager::new();
    let mut is_window_opening = !is_daemon;

    let mut compositor = None;
    let mut events = Vec::new();
    let mut messages = shell::Bus::new();
    let mut actions = 0;

    let mut ui_caches = FxHashMap::default();
    let mut user_interfaces = ManuallyDrop::new(FxHashMap::default());
    let mut clipboard = Clipboard::new();

    #[cfg(target_os = "android")]
    {
        crate::android::ime::set_sender({
            let proxy = proxy.clone();

            move |window, event| {
                let _ = proxy.send_action(Action::Event { window, event });
            }
        });

        crate::android::ime::attach();
    }

    #[cfg(all(feature = "linux-theme-detection", target_os = "linux"))]
    let mut system_theme = {
        let to_mode = |color_scheme| match color_scheme {
            mundy::ColorScheme::NoPreference => theme::Mode::None,
            mundy::ColorScheme::Light => theme::Mode::Light,
            mundy::ColorScheme::Dark => theme::Mode::Dark,
        };

        runtime.run(
            mundy::Preferences::stream(mundy::Interest::ColorScheme)
                .map(move |preferences| {
                    Action::System(system::Action::NotifyTheme(to_mode(
                        preferences.color_scheme,
                    )))
                })
                .boxed(),
        );

        runtime
            .enter(|| {
                mundy::Preferences::once_blocking(
                    mundy::Interest::ColorScheme,
                    core::time::Duration::from_millis(200),
                )
            })
            .map(|preferences| to_mode(preferences.color_scheme))
            .unwrap_or_default()
    };

    #[cfg(not(all(feature = "linux-theme-detection", target_os = "linux")))]
    let mut system_theme = _system_theme.try_recv().ok().flatten().unwrap_or_default();

    log::info!("System theme: {system_theme:?}");

    'next_event: loop {
        // Empty the queue if possible
        let event = if let Ok(event) = event_receiver.try_recv() {
            Some(event)
        } else {
            event_receiver.next().await
        };

        let Some(event) = event else {
            break;
        };

        match event {
            Event::WindowCreated {
                id,
                window,
                exit_on_close_request,
                make_visible,
                on_open,
            } => {
                if compositor.is_none() {
                    let (compositor_sender, compositor_receiver) = oneshot::channel();

                    let create_compositor = {
                        let window = window.clone();
                        let backend_settings = backend_settings.clone();
                        let display_handle = display_handle.clone();
                        let proxy = proxy.clone();
                        let default_fonts = default_fonts.clone();

                        async move {
                            let shell = Shell::new(proxy.clone());

                            let mut compositor =
                                <P::Renderer as compositor::Default>::Compositor::new(
                                    backend_settings,
                                    display_handle,
                                    window,
                                    shell,
                                )
                                .await;

                            if let Ok(compositor) = &mut compositor {
                                for font in default_fonts {
                                    compositor.load_font(font.clone());
                                }
                            }

                            compositor_sender
                                .send(compositor)
                                .ok()
                                .expect("Send compositor");

                            // HACK! Send a proxy event on completion to trigger
                            // a runtime re-poll
                            // TODO: Send compositor through proxy (?)
                            {
                                let (sender, _receiver) = oneshot::channel();

                                proxy.send_action(Action::Window(
                                    runtime::window::Action::GetLatest(sender),
                                ));
                            }
                        }
                    };

                    #[cfg(target_arch = "wasm32")]
                    wasm_bindgen_futures::spawn_local(create_compositor);

                    #[cfg(not(target_arch = "wasm32"))]
                    runtime.block_on(create_compositor);

                    match compositor_receiver.await.expect("Wait for compositor") {
                        Ok(new_compositor) => {
                            compositor = Some(new_compositor);
                        }
                        Err(error) => {
                            let _ = control_sender.start_send(Control::Crash(error.into()));
                            continue;
                        }
                    }
                }

                let window_theme = window
                    .theme()
                    .map(conversion::theme_mode)
                    .unwrap_or_default();

                if system_theme != window_theme {
                    system_theme = window_theme;

                    runtime.broadcast(subscription::Event::SystemThemeChanged(window_theme));
                }

                let is_first = window_manager.is_empty();
                let window = window_manager.insert(
                    id,
                    window,
                    &program,
                    compositor.as_mut().expect("Compositor must be initialized"),
                    proxy.clone(),
                    renderer_settings,
                    exit_on_close_request,
                    system_theme,
                );

                #[cfg(target_os = "android")]
                crate::android::ime::set_window(id);

                window
                    .raw
                    .set_theme(conversion::window_theme(window.state.theme_mode()));

                debug::theme_changed(|| {
                    if is_first {
                        theme::Base::seed(window.state.theme())
                    } else {
                        None
                    }
                });

                let logical_size = window.state.logical_size();

                window.renderer.hint(window.state.scale());

                let _ = user_interfaces.insert(
                    id,
                    build_user_interface(
                        &program,
                        user_interface::Cache::default(),
                        &mut window.renderer,
                        logical_size,
                        id,
                    ),
                );
                let _ = ui_caches.insert(id, user_interface::Cache::default());

                if make_visible {
                    window.raw.set_visible(true);
                }

                events.push((
                    id,
                    core::Event::Window(window::Event::Opened {
                        position: window.position(),
                        size: window.state.logical_size(),
                        scale_factor: window.raw.scale_factor() as f32,
                    }),
                ));

                let _ = on_open.send(id);
                is_window_opening = false;
            }
            Event::EventLoopAwakened(event) => {
                match event {
                    // Android destroys the native window when the app goes to the
                    // background, so every surface is stale when it comes back.
                    // A redraw is requested; the present logic will recreate any
                    // surface that reports itself as lost.
                    #[cfg(target_os = "android")]
                    event::Event::Resumed => {
                        let Some(current_compositor) = compositor.as_mut() else {
                            continue;
                        };

                        // The native window is recreated every time the app
                        // returns from the background, so every surface has to
                        // be rebuilt as well; presenting to a destroyed one
                        // fails silently on some drivers.
                        for (_id, window) in window_manager.iter_mut() {
                            window.surface = current_compositor.create_surface(window.raw.clone());
                            window.configure_surface(current_compositor);
                            window.surface_error_at = None;

                            window.raw.request_redraw();
                        }
                    }
                    event::Event::NewEvents(event::StartCause::Init) => {
                        for (_id, window) in window_manager.iter_mut() {
                            window.raw.request_redraw();
                        }
                    }
                    event::Event::NewEvents(event::StartCause::ResumeTimeReached { .. }) => {
                        let now = Instant::now();

                        for (_id, window) in window_manager.iter_mut() {
                            if let Some(redraw_at) = window.redraw_at
                                && redraw_at <= now
                            {
                                window.raw.request_redraw();
                                window.redraw_at = None;
                            }
                        }

                        if let Some(redraw_at) = window_manager.redraw_at() {
                            let _ = control_sender
                                .start_send(Control::ChangeFlow(ControlFlow::WaitUntil(redraw_at)));
                        } else {
                            let _ =
                                control_sender.start_send(Control::ChangeFlow(ControlFlow::Wait));
                        }
                    }
                    event::Event::PlatformSpecific(event::PlatformSpecific::MacOS(
                        event::MacOS::ReceivedUrl(url),
                    )) => {
                        runtime.broadcast(subscription::Event::PlatformSpecific(
                            subscription::PlatformSpecific::MacOS(
                                subscription::MacOS::ReceivedUrl(url),
                            ),
                        ));
                    }
                    event::Event::UserEvent(action) => {
                        run_action(
                            action,
                            &program,
                            &proxy,
                            &mut runtime,
                            &mut compositor,
                            &mut events,
                            &mut messages,
                            &mut clipboard,
                            &mut control_sender,
                            &mut user_interfaces,
                            &mut window_manager,
                            &mut ui_caches,
                            &mut is_window_opening,
                            &mut system_theme,
                            &mut renderer_settings,
                        );
                        actions += 1;
                    }
                    event::Event::WindowEvent {
                        window_id: id,
                        event: event::WindowEvent::RedrawRequested,
                        ..
                    } => {
                        let Some(mut current_compositor) = compositor.as_mut() else {
                            continue;
                        };

                        let Some((id, mut window)) = window_manager.get_mut_alias(id) else {
                            continue;
                        };

                        let physical_size = window.state.physical_size();
                        let mut logical_size = window.state.logical_size();

                        if physical_size.width == 0 || physical_size.height == 0 {
                            continue;
                        }

                        let frame_time = Instant::now();

                        // Window was resized between redraws
                        if window.surface_version != window.state.surface_version() {
                            window.configure_surface(current_compositor);
                            window.reanchor(frame_time);

                            let ui = user_interfaces.remove(&id).expect("Remove user interface");

                            let layout_span = debug::layout(id);
                            let _ = user_interfaces
                                .insert(id, ui.relayout(logical_size, &mut window.renderer));
                            layout_span.finish();
                        }

                        let redraw_event = core::Event::Window(window::Event::RedrawRequested(
                            window.tick(frame_time),
                        ));

                        let cursor = window.state.cursor();

                        let mut interface =
                            user_interfaces.get_mut(&id).expect("Get user interface");

                        let interact_span = debug::interact(id);
                        let mut redraw_count = 0;

                        let state = loop {
                            let message_count = messages.len();
                            let (state, _) = interface.update(
                                &window.raw,
                                &window.waker,
                                slice::from_ref(&redraw_event),
                                cursor,
                                &mut window.renderer,
                                &mut messages,
                            );

                            if redraw_count >= 2 {
                                log::warn!(
                                    "3 consecutive RedrawRequested events produced invalidation"
                                );

                                break state;
                            }

                            if message_count == messages.len() {
                                match state {
                                    user_interface::State::Outdated => {}
                                    user_interface::State::Updated { change, .. } => match change {
                                        user_interface::Change::None => break state,
                                        user_interface::Change::Overlay => {
                                            redraw_count += 1;
                                            continue;
                                        }
                                        user_interface::Change::Layout => {}
                                    },
                                }
                            }

                            redraw_count += 1;

                            if !messages.is_empty()
                                || matches!(state, user_interface::State::Outdated)
                            {
                                let caches: FxHashMap<_, _> =
                                    ManuallyDrop::into_inner(user_interfaces)
                                        .into_iter()
                                        .map(|(id, interface)| (id, interface.into_cache()))
                                        .collect();

                                let actions = update(&mut program, &mut runtime, &mut messages);

                                user_interfaces = ManuallyDrop::new(build_user_interfaces(
                                    &program,
                                    &mut window_manager,
                                    caches,
                                    &mut proxy,
                                ));

                                for action in actions {
                                    // Defer all window actions to avoid compositor
                                    // race conditions while redrawing
                                    if let Action::Window(_) = action {
                                        proxy.send_action(action);
                                        continue;
                                    }

                                    run_action(
                                        action,
                                        &program,
                                        &proxy,
                                        &mut runtime,
                                        &mut compositor,
                                        &mut events,
                                        &mut messages,
                                        &mut clipboard,
                                        &mut control_sender,
                                        &mut user_interfaces,
                                        &mut window_manager,
                                        &mut ui_caches,
                                        &mut is_window_opening,
                                        &mut system_theme,
                                        &mut renderer_settings,
                                    );
                                }

                                for (window_id, window) in window_manager.iter_mut() {
                                    // We are already redrawing this window
                                    if window_id == id {
                                        continue;
                                    }

                                    window.raw.request_redraw();
                                }

                                let Some(next_compositor) = compositor.as_mut() else {
                                    continue 'next_event;
                                };

                                current_compositor = next_compositor;
                                window = window_manager.get_mut(id).unwrap();

                                // Window scale factor changed during a redraw request
                                if logical_size != window.state.logical_size() {
                                    logical_size = window.state.logical_size();

                                    log::debug!(
                                        "Window scale factor changed during a redraw request"
                                    );

                                    let ui =
                                        user_interfaces.remove(&id).expect("Remove user interface");

                                    let layout_span = debug::layout(id);
                                    let _ = user_interfaces.insert(
                                        id,
                                        ui.relayout(logical_size, &mut window.renderer),
                                    );
                                    layout_span.finish();
                                }

                                interface = user_interfaces.get_mut(&id).unwrap();
                            }
                        };
                        interact_span.finish();

                        let draw_span = debug::draw(id);
                        interface.draw(
                            &mut window.renderer,
                            window.state.theme(),
                            &renderer::Style {
                                text_color: window.state.text_color(),
                            },
                            cursor,
                        );
                        draw_span.finish();

                        if let user_interface::State::Updated {
                            redraw_request,
                            input_method,
                            mouse_interaction,
                            clipboard: clipboard_requests,
                            ..
                        } = state
                        {
                            window.request_redraw(redraw_request);
                            window.request_input_method(input_method);
                            window.update_mouse(mouse_interaction);

                            run_clipboard(&mut proxy, &mut clipboard, clipboard_requests, id);
                        }

                        runtime.broadcast(subscription::Event::Interaction {
                            window: id,
                            event: redraw_event,
                            status: core::event::Status::Ignored,
                        });

                        window.draw_preedit();

                        let present_span = debug::present(id);
                        match current_compositor.present(
                            &mut window.renderer,
                            &mut window.surface,
                            window.state.viewport(),
                            window.state.background_color(),
                            || window.raw.pre_present_notify(),
                        ) {
                            Ok(()) => {
                                present_span.finish();
                            }
                            Err(error) => match error {
                                compositor::SurfaceError::OutOfMemory => {
                                    // This is an unrecoverable error.
                                    panic!("{error:?}");
                                }
                                compositor::SurfaceError::Occluded => {
                                    present_span.finish();

                                    // Do nothing and wait for window to become visible again
                                }
                                compositor::SurfaceError::Timeout => {
                                    present_span.finish();

                                    window.raw.request_redraw();
                                }
                                compositor::SurfaceError::Lost
                                | compositor::SurfaceError::Outdated
                                | compositor::SurfaceError::Other => {
                                    present_span.finish();

                                    // Recreate at most once a second, and do not request a redraw in
                                    // between, so a surface that keeps failing cannot spin the loop.
                                    let due = matches!(error, compositor::SurfaceError::Outdated)
                                        || window
                                            .surface_error_at
                                            .is_none_or(|at| at.elapsed() > Duration::from_secs(1));

                                    if due {
                                        window.surface_error_at = Some(Instant::now());

                                        log::warn!(
                                            "Error {error:?} when presenting surface. Recovering it."
                                        );

                                        if matches!(error, compositor::SurfaceError::Lost) {
                                            window.surface = current_compositor
                                                .create_surface(window.raw.clone());
                                        }

                                        window.configure_surface(current_compositor);
                                        window.raw.request_redraw();
                                    }
                                }
                            },
                        }
                    }
                    event::Event::WindowEvent {
                        event: window_event,
                        window_id,
                    } => {
                        if !is_daemon
                            && matches!(window_event, winit::event::WindowEvent::Destroyed)
                            && !is_window_opening
                            && window_manager.is_empty()
                        {
                            control_sender
                                .start_send(Control::Exit)
                                .expect("Send control action");

                            continue;
                        }

                        let Some((id, window)) = window_manager.get_mut_alias(window_id) else {
                            continue;
                        };

                        match window_event {
                            winit::event::WindowEvent::Resized(_)
                            | winit::event::WindowEvent::Occluded(false) => {
                                window.raw.request_redraw();
                            }
                            winit::event::WindowEvent::ThemeChanged(theme) => {
                                let mode = conversion::theme_mode(theme);

                                if mode != system_theme {
                                    system_theme = mode;

                                    runtime
                                        .broadcast(subscription::Event::SystemThemeChanged(mode));
                                }
                            }
                            _ => {}
                        }

                        if matches!(window_event, winit::event::WindowEvent::CloseRequested)
                            && window.exit_on_close_request
                        {
                            run_action(
                                Action::Window(runtime::window::Action::Close(id)),
                                &program,
                                &proxy,
                                &mut runtime,
                                &mut compositor,
                                &mut events,
                                &mut messages,
                                &mut clipboard,
                                &mut control_sender,
                                &mut user_interfaces,
                                &mut window_manager,
                                &mut ui_caches,
                                &mut is_window_opening,
                                &mut system_theme,
                                &mut renderer_settings,
                            );
                        } else {
                            window.state.update(&program, &window.raw, &window_event);

                            if let Some(event) = conversion::window_event(
                                window_event,
                                window.state.scale_factor(),
                                window.state.modifiers(),
                            ) {
                                events.push((id, event));
                            }
                        }
                    }
                    event::Event::AboutToWait => {
                        if actions > 0 {
                            proxy.free_slots(actions);
                            actions = 0;
                        }

                        if events.is_empty() && messages.is_empty() && window_manager.is_idle() {
                            continue;
                        }

                        let mut uis_stale = false;

                        for (id, window) in window_manager.iter_mut() {
                            let interact_span = debug::interact(id);
                            let mut window_events = vec![];

                            events.retain(|(window_id, event)| {
                                if *window_id == id {
                                    window_events.push(event.clone());
                                    false
                                } else {
                                    true
                                }
                            });

                            if window_events.is_empty() {
                                continue;
                            }

                            // A touch means the user wants to interact again,
                            // even if they dismissed the keyboard earlier.
                            #[cfg(target_os = "android")]
                            if window_events.iter().any(|event| {
                                matches!(
                                    event,
                                    core::Event::Touch(
                                        crate::core::touch::Event::FingerPressed { .. }
                                    ) | core::Event::Mouse(
                                        crate::core::mouse::Event::ButtonPressed(_)
                                    )
                                )
                            }) {
                                crate::android::ime::resume();
                            }

                            // Android has no window decorations: the back
                            // gesture is the natural "close" action, but
                            // widgets get a chance to consume it first (a
                            // modal, for instance).
                            #[cfg(target_os = "android")]
                            let back_events: Vec<usize> = window_events
                                .iter()
                                .enumerate()
                                .filter(|(_, event)| {
                                    matches!(
                                        event,
                                        core::Event::Keyboard(
                                            core::keyboard::Event::KeyPressed {
                                                key: core::keyboard::Key::Named(
                                                    crate::core::keyboard::key::Named::BrowserBack
                                                ),
                                                ..
                                            }
                                        )
                                    )
                                })
                                .map(|(index, _)| index)
                                .collect();

                            let (ui_state, statuses) = user_interfaces
                                .get_mut(&id)
                                .expect("Get user interface")
                                .update(
                                    &window.raw,
                                    &window.waker,
                                    &window_events,
                                    window.state.cursor(),
                                    &mut window.renderer,
                                    &mut messages,
                                );

                            #[cfg(target_os = "android")]
                            for index in back_events {
                                if matches!(
                                    statuses.get(index),
                                    Some(core::event::Status::Ignored)
                                ) {
                                    log::info!(
                                        "android: back was not handled, exiting"
                                    );

                                    let _ = proxy.send_action(Action::Exit);
                                }
                            }

                            #[cfg(feature = "unconditional-rendering")]
                            window.request_redraw(window::RedrawRequest::NextFrame);

                            match ui_state {
                                user_interface::State::Updated {
                                    redraw_request: _redraw_request,
                                    mouse_interaction,
                                    clipboard: clipboard_requests,
                                    ..
                                } => {
                                    window.update_mouse(mouse_interaction);

                                    #[cfg(not(feature = "unconditional-rendering"))]
                                    window.request_redraw(_redraw_request);

                                    run_clipboard(
                                        &mut proxy,
                                        &mut clipboard,
                                        clipboard_requests,
                                        id,
                                    );
                                }
                                user_interface::State::Outdated => {
                                    uis_stale = true;
                                }
                            }

                            for (event, status) in window_events.into_iter().zip(statuses) {
                                runtime.broadcast(subscription::Event::Interaction {
                                    window: id,
                                    event,
                                    status,
                                });
                            }

                            interact_span.finish();
                        }

                        // Touchscreens have no hover: once the batch has been
                        // dispatched, the pointer of a lifted finger is dropped
                        // so widgets stop painting hover states.
                        for (_id, window) in window_manager.iter_mut() {
                            if window.state.settle_touch() {
                                window.raw.request_redraw();
                            }
                        }

                        for (id, event) in events.drain(..) {
                            runtime.broadcast(subscription::Event::Interaction {
                                window: id,
                                event,
                                status: core::event::Status::Ignored,
                            });
                        }

                        if !messages.is_empty() || uis_stale {
                            let cached_interfaces: FxHashMap<_, _> =
                                ManuallyDrop::into_inner(user_interfaces)
                                    .into_iter()
                                    .map(|(id, ui)| (id, ui.into_cache()))
                                    .collect();

                            let actions = update(&mut program, &mut runtime, &mut messages);

                            user_interfaces = ManuallyDrop::new(build_user_interfaces(
                                &program,
                                &mut window_manager,
                                cached_interfaces,
                                &mut proxy,
                            ));

                            for action in actions {
                                run_action(
                                    action,
                                    &program,
                                    &proxy,
                                    &mut runtime,
                                    &mut compositor,
                                    &mut events,
                                    &mut messages,
                                    &mut clipboard,
                                    &mut control_sender,
                                    &mut user_interfaces,
                                    &mut window_manager,
                                    &mut ui_caches,
                                    &mut is_window_opening,
                                    &mut system_theme,
                                    &mut renderer_settings,
                                );
                            }

                            for (_id, window) in window_manager.iter_mut() {
                                window.raw.request_redraw();
                            }
                        }

                        if let Some(redraw_at) = window_manager.redraw_at() {
                            let _ = control_sender
                                .start_send(Control::ChangeFlow(ControlFlow::WaitUntil(redraw_at)));
                        } else {
                            let _ =
                                control_sender.start_send(Control::ChangeFlow(ControlFlow::Wait));
                        }
                    }
                    _ => {}
                }
            }
            Event::Exit => break,
        }
    }

    let _ = ManuallyDrop::into_inner(user_interfaces);
}

/// Builds a window's [`UserInterface`] for the [`Program`].
fn build_user_interface<'a, P: Program>(
    program: &'a program::Instance<P>,
    cache: user_interface::Cache,
    renderer: &mut P::Renderer,
    size: Size,
    id: window::Id,
) -> UserInterface<'a, P::Message, P::Theme, P::Renderer>
where
    P::Theme: theme::Base,
{
    let view_span = debug::view(id);
    let view = program.view(id);
    view_span.finish();

    let layout_span = debug::layout(id);
    let user_interface = UserInterface::build(view, size, cache, renderer);
    layout_span.finish();

    user_interface
}

fn update<P: Program, E: Executor>(
    program: &mut program::Instance<P>,
    runtime: &mut Runtime<E, Proxy<P::Message>, Action<P::Message>>,
    messages: &mut shell::Bus<P::Message>,
) -> Vec<Action<P::Message>>
where
    P::Theme: theme::Base,
{
    use futures::futures;

    let mut actions = Vec::new();
    let mut outputs = Vec::new();

    while !messages.is_empty() {
        for (message, _receipt) in messages.drain() {
            let task = runtime.enter(|| program.update(message));

            if let Some(mut stream) = runtime::task::into_stream(task) {
                let waker = futures::task::noop_waker_ref();
                let mut context = futures::task::Context::from_waker(waker);

                // Run immediately available actions synchronously (e.g. widget operations)
                loop {
                    match runtime.enter(|| stream.poll_next_unpin(&mut context)) {
                        futures::task::Poll::Ready(Some(Action::Output(output))) => {
                            outputs.push(output);
                        }
                        futures::task::Poll::Ready(Some(action)) => {
                            actions.push(action);
                        }
                        futures::task::Poll::Ready(None) => {
                            break;
                        }
                        futures::task::Poll::Pending => {
                            runtime.run(stream);
                            break;
                        }
                    }
                }
            }
        }

        for output in outputs.drain(..) {
            let _ = messages.push(output);
        }
    }

    let subscription = runtime.enter(|| program.subscription());
    let recipes = subscription::into_recipes(subscription.map(Action::Output));

    runtime.track(recipes);

    actions
}

fn run_action<'a, P, C>(
    action: Action<P::Message>,
    program: &'a program::Instance<P>,
    _proxy: &Proxy<P::Message>,
    runtime: &mut Runtime<P::Executor, Proxy<P::Message>, Action<P::Message>>,
    compositor: &mut Option<C>,
    events: &mut Vec<(window::Id, core::Event)>,
    messages: &mut shell::Bus<P::Message>,
    clipboard: &mut Clipboard,
    control_sender: &mut mpsc::UnboundedSender<Control>,
    interfaces: &mut FxHashMap<window::Id, UserInterface<'a, P::Message, P::Theme, P::Renderer>>,
    window_manager: &mut window::Manager<P, C>,
    ui_caches: &mut FxHashMap<window::Id, user_interface::Cache>,
    is_window_opening: &mut bool,
    system_theme: &mut theme::Mode,
    renderer_settings: &mut renderer::Settings,
) where
    P: Program,
    C: Compositor<Renderer = P::Renderer> + 'static,
    P::Theme: theme::Base,
{
    use crate::core::Renderer as _;
    use crate::runtime::backend;
    use crate::runtime::clipboard;
    use crate::runtime::window;

    match action {
        Action::Output(message) => {
            let _ = messages.push(message);
        }
        Action::Clipboard(action) => match action {
            clipboard::Action::Read { kind, channel } => {
                clipboard.read(kind, move |result| {
                    let _ = channel.send(result);
                });
            }
            clipboard::Action::Write { content, channel } => {
                clipboard.write(content, move |result| {
                    let _ = channel.send(result);
                });
            }
        },
        Action::Window(action) => match action {
            window::Action::Open(id, settings, channel) => {
                let monitor = window_manager.last_monitor();

                control_sender
                    .start_send(Control::CreateWindow {
                        id,
                        settings,
                        title: program.title(id),
                        scale_factor: program.scale_factor(id),
                        monitor,
                        on_open: channel,
                    })
                    .expect("Send control action");

                *is_window_opening = true;
            }
            window::Action::Close(id) => {
                let _ = ui_caches.remove(&id);
                let _ = interfaces.remove(&id);

                if window_manager.remove(id).is_some() {
                    events.push((id, core::Event::Window(core::window::Event::Closed)));
                }

                if window_manager.is_empty() {
                    *compositor = None;
                }
            }
            window::Action::GetOldest(channel) => {
                let id = window_manager.iter_mut().next().map(|(id, _window)| id);

                let _ = channel.send(id);
            }
            window::Action::GetLatest(channel) => {
                let id = window_manager.iter_mut().last().map(|(id, _window)| id);

                let _ = channel.send(id);
            }
            window::Action::Drag(id) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let _ = window.raw.drag_window();
                }
            }
            window::Action::DragResize(id, direction) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let _ = window
                        .raw
                        .drag_resize_window(conversion::resize_direction(direction));
                }
            }
            window::Action::Resize(id, size) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let _ = window.raw.request_inner_size(
                        winit::dpi::LogicalSize {
                            width: size.width,
                            height: size.height,
                        }
                        .to_physical::<f32>(f64::from(window.state.scale_factor())),
                    );
                }
            }
            window::Action::SetMinSize(id, size) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_min_inner_size(size.map(|size| {
                        winit::dpi::LogicalSize {
                            width: size.width,
                            height: size.height,
                        }
                        .to_physical::<f32>(f64::from(window.state.scale_factor()))
                    }));
                }
            }
            window::Action::SetMaxSize(id, size) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_max_inner_size(size.map(|size| {
                        winit::dpi::LogicalSize {
                            width: size.width,
                            height: size.height,
                        }
                        .to_physical::<f32>(f64::from(window.state.scale_factor()))
                    }));
                }
            }
            window::Action::SetResizeIncrements(id, increments) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_resize_increments(increments.map(|size| {
                        winit::dpi::LogicalSize {
                            width: size.width,
                            height: size.height,
                        }
                        .to_physical::<f32>(f64::from(window.state.scale_factor()))
                    }));
                }
            }
            window::Action::SetResizable(id, resizable) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_resizable(resizable);
                }
            }
            window::Action::GetSize(id, channel) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let size = window.state.logical_size();
                    let _ = channel.send(Size::new(size.width, size.height));
                }
            }
            window::Action::GetMaximized(id, channel) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let _ = channel.send(window.raw.is_maximized());
                }
            }
            window::Action::Maximize(id, maximized) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_maximized(maximized);
                }
            }
            window::Action::GetMinimized(id, channel) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let _ = channel.send(window.raw.is_minimized());
                }
            }
            window::Action::Minimize(id, minimized) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_minimized(minimized);
                }
            }
            window::Action::GetPosition(id, channel) => {
                if let Some(window) = window_manager.get(id) {
                    let position = window
                        .raw
                        .outer_position()
                        .map(|position| {
                            let position = position.to_logical::<f32>(window.raw.scale_factor());

                            Point::new(position.x, position.y)
                        })
                        .ok();

                    let _ = channel.send(position);
                }
            }
            window::Action::GetScaleFactor(id, channel) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let scale_factor = window.raw.scale_factor();

                    let _ = channel.send(scale_factor as f32);
                }
            }
            window::Action::Move(id, position) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_outer_position(winit::dpi::LogicalPosition {
                        x: position.x,
                        y: position.y,
                    });
                }
            }
            window::Action::SetMode(id, mode) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_visible(conversion::visible(mode));
                    window
                        .raw
                        .set_fullscreen(conversion::fullscreen(window.raw.current_monitor(), mode));
                }
            }
            window::Action::SetIcon(id, icon) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_window_icon(conversion::icon(icon));
                }
            }
            window::Action::GetMode(id, channel) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let mode = if window.raw.is_visible().unwrap_or(true) {
                        conversion::mode(window.raw.fullscreen())
                    } else {
                        core::window::Mode::Hidden
                    };

                    let _ = channel.send(mode);
                }
            }
            window::Action::ToggleMaximize(id) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_maximized(!window.raw.is_maximized());
                }
            }
            window::Action::ToggleDecorations(id) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_decorations(!window.raw.is_decorated());
                }
            }
            window::Action::RequestUserAttention(id, attention_type) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window
                        .raw
                        .request_user_attention(attention_type.map(conversion::user_attention));
                }
            }
            window::Action::GainFocus(id) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.focus_window();
                }
            }
            window::Action::SetLevel(id, level) => {
                if let Some(window) = window_manager.get_mut(id) {
                    window.raw.set_window_level(conversion::window_level(level));
                }
            }
            window::Action::ShowSystemMenu(id) => {
                if let Some(window) = window_manager.get_mut(id)
                    && let mouse::Cursor::Available(point) = window.state.cursor()
                {
                    window.raw.show_window_menu(winit::dpi::LogicalPosition {
                        x: point.x,
                        y: point.y,
                    });
                }
            }
            window::Action::GetRawId(id, channel) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let _ = channel.send(window.raw.id().into());
                }
            }
            window::Action::Run(id, f) => {
                if let Some(window) = window_manager.get_mut(id) {
                    f(&window.raw);
                }
            }
            window::Action::Screenshot(id, channel) => {
                if let Some(window) = window_manager.get_mut(id)
                    && let Some(compositor) = compositor
                {
                    let bytes = compositor.screenshot(
                        &mut window.renderer,
                        window.state.viewport(),
                        window.state.background_color(),
                    );

                    let _ = channel.send(core::window::Screenshot::new(
                        bytes,
                        window.state.physical_size(),
                        window.state.scale_factor(),
                    ));
                }
            }
            window::Action::EnableMousePassthrough(id) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let _ = window.raw.set_cursor_hittest(false);
                }
            }
            window::Action::DisableMousePassthrough(id) => {
                if let Some(window) = window_manager.get_mut(id) {
                    let _ = window.raw.set_cursor_hittest(true);
                }
            }
            window::Action::GetMonitorSize(id, channel) => {
                if let Some(window) = window_manager.get(id) {
                    let size = window.raw.current_monitor().map(|monitor| {
                        let scale = window.state.scale_factor();
                        let size = monitor.size().to_logical(f64::from(scale));

                        Size::new(size.width, size.height)
                    });

                    let _ = channel.send(size);
                }
            }
            window::Action::SetAllowAutomaticTabbing(enabled) => {
                control_sender
                    .start_send(Control::SetAutomaticWindowTabbing(enabled))
                    .expect("Send control action");
            }
            window::Action::RedrawAll => {
                for (_id, window) in window_manager.iter_mut() {
                    window.raw.request_redraw();
                }
            }
            window::Action::RelayoutAll => {
                for (id, window) in window_manager.iter_mut() {
                    if let Some(ui) = interfaces.remove(&id) {
                        let _ = interfaces.insert(
                            id,
                            ui.relayout(window.state.logical_size(), &mut window.renderer),
                        );
                    }

                    window.raw.request_redraw();
                }
            }
        },
        Action::System(action) => match action {
            system::Action::GetInformation(_channel) => {
                #[cfg(feature = "sysinfo")]
                {
                    if let Some(compositor) = compositor {
                        let graphics_info = compositor.information();

                        let _ = std::thread::spawn(move || {
                            let information = system_information(graphics_info);

                            let _ = _channel.send(information);
                        });
                    }
                }
            }
            system::Action::GetTheme(channel) => {
                let _ = channel.send(*system_theme);
            }
            system::Action::NotifyTheme(mode) => {
                if mode != *system_theme {
                    *system_theme = mode;

                    runtime.broadcast(subscription::Event::SystemThemeChanged(mode));
                }

                let Some(theme) = conversion::window_theme(mode) else {
                    return;
                };

                for (_id, window) in window_manager.iter_mut() {
                    window.state.update(
                        program,
                        &window.raw,
                        &winit::event::WindowEvent::ThemeChanged(theme),
                    );
                }
            }
        },
        Action::Font(action) => match action {
            font::Action::Load { bytes, channel } => {
                if let Some(compositor) = compositor {
                    let result = compositor.load_font(bytes.clone());
                    let _ = channel.send(result);
                }
            }
            font::Action::List { channel } => {
                if let Some(compositor) = compositor {
                    let fonts = compositor.list_fonts();
                    let _ = channel.send(fonts);
                }
            }
            font::Action::SetDefaults { font, text_size } => {
                renderer_settings.font = font;
                renderer_settings.text_size = text_size;

                let Some(compositor) = compositor else {
                    return;
                };

                // Recreate renderers and relayout all windows
                for (id, window) in window_manager.iter_mut() {
                    window.renderer = compositor.create_renderer(*renderer_settings);

                    let Some(ui) = interfaces.remove(&id) else {
                        continue;
                    };

                    let size = window.state.logical_size();
                    let ui = ui.relayout(size, &mut window.renderer);
                    let _ = interfaces.insert(id, ui);

                    window.raw.request_redraw();
                }
            }
        },
        Action::Widget(operation) => {
            let mut current_operation = Some(operation);

            while let Some(mut operation) = current_operation.take() {
                for (id, ui) in interfaces.iter_mut() {
                    if let Some(window) = window_manager.get_mut(*id) {
                        ui.operate(&window.renderer, operation.as_mut());
                    }
                }

                match operation.finish() {
                    operation::Outcome::None => {}
                    operation::Outcome::Some(()) => {}
                    operation::Outcome::Chain(next) => {
                        current_operation = Some(next);
                    }
                }
            }

            // Redraw all windows
            for (_, window) in window_manager.iter_mut() {
                window.raw.request_redraw();
            }
        }
        Action::Image(action) => match action {
            image::Action::Allocate(handle, sender) => {
                // TODO: Shared image cache in compositor
                if let Some((_id, window)) = window_manager.iter_mut().next() {
                    window.renderer.allocate_image(&handle, move |allocation| {
                        let _ = sender.send(allocation);
                    });
                }
            }
        },
        Action::Backend(action) => match action {
            #[cfg(not(target_arch = "wasm32"))]
            backend::Action::Configure(settings, sender) => {
                let shell = Shell::new(_proxy.clone());

                let mut new_compositor = if let Some(window) = window_manager.first() {
                    match runtime.block_on(C::new(
                        settings,
                        window.raw.clone(),
                        window.raw.clone(),
                        shell,
                    )) {
                        Ok(compositor) => compositor,
                        Err(error) => {
                            let _ = sender.send(Err(error));
                            return;
                        }
                    }
                } else {
                    return;
                };

                graphics::cache::invalidate_all();

                window_manager.replace_with(|mut window| {
                    drop(window.renderer);
                    drop(window.surface);

                    window.renderer = new_compositor.create_renderer(*renderer_settings);
                    window.surface = new_compositor.create_surface(window.raw.clone());
                    window.configure_surface(&mut new_compositor);

                    window
                });

                *compositor = Some(new_compositor);

                let _ = sender.send(Ok(()));
            }
            #[cfg(target_arch = "wasm32")]
            backend::Action::Configure(_, _) => {}
        },
        Action::Event { window, event } => {
            events.push((window, event));
        }
        Action::Tick => {
            for (_id, window) in window_manager.iter_mut() {
                window.renderer.tick();
            }
        }
        Action::Reload => {
            for (id, window) in window_manager.iter_mut() {
                let Some(ui) = interfaces.remove(&id) else {
                    continue;
                };

                let cache = ui.into_cache();
                let size = window.state.logical_size();

                let _ = interfaces.insert(
                    id,
                    build_user_interface(program, cache, &mut window.renderer, size, id),
                );

                window.raw.request_redraw();
            }
        }
        Action::Exit => {
            control_sender
                .start_send(Control::Exit)
                .expect("Send control action");
        }
    }
}

/// Build the user interface for every window.
pub fn build_user_interfaces<'a, P: Program, C>(
    program: &'a program::Instance<P>,
    window_manager: &mut window::Manager<P, C>,
    mut cached_user_interfaces: FxHashMap<window::Id, user_interface::Cache>,
    proxy: &mut Proxy<P::Message>,
) -> FxHashMap<window::Id, UserInterface<'a, P::Message, P::Theme, P::Renderer>>
where
    C: Compositor<Renderer = P::Renderer>,
    P::Theme: theme::Base,
{
    for (id, window) in window_manager.iter_mut() {
        let old_size = window.state.logical_size();

        window.state.synchronize(program, id, &window.raw);

        let new_size = window.state.logical_size();

        if old_size != new_size {
            proxy.send_action(Action::Event {
                window: id,
                event: core::Event::Window(window::Event::Resized(new_size)),
            });
        }

        window.renderer.hint(window.state.scale());
    }

    debug::theme_changed(|| {
        window_manager
            .first()
            .and_then(|window| theme::Base::seed(window.state.theme()))
    });

    cached_user_interfaces
        .drain()
        .filter_map(|(id, cache)| {
            let window = window_manager.get_mut(id)?;

            Some((
                id,
                build_user_interface(
                    program,
                    cache,
                    &mut window.renderer,
                    window.state.logical_size(),
                    id,
                ),
            ))
        })
        .collect()
}

/// Returns true if the provided event should cause a [`Program`] to
/// exit.
pub fn user_force_quit(
    event: &winit::event::WindowEvent,
    _modifiers: winit::keyboard::ModifiersState,
) -> bool {
    match event {
        #[cfg(target_os = "macos")]
        winit::event::WindowEvent::KeyboardInput {
            event:
                winit::event::KeyEvent {
                    logical_key: winit::keyboard::Key::Character(c),
                    state: winit::event::ElementState::Pressed,
                    ..
                },
            ..
        } if c == "q" && _modifiers.super_key() => true,
        _ => false,
    }
}

#[cfg(feature = "sysinfo")]
fn system_information(graphics: compositor::Information) -> system::Information {
    use sysinfo::{Process, System};

    let mut system = System::new_all();
    system.refresh_all();

    let cpu_brand = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().to_string())
        .unwrap_or_default();

    let memory_used = sysinfo::get_current_pid()
        .and_then(|pid| system.process(pid).ok_or("Process not found"))
        .map(Process::memory)
        .ok();

    system::Information {
        system_name: System::name(),
        system_kernel: System::kernel_version(),
        system_version: System::long_os_version(),
        system_short_version: System::os_version(),
        cpu_brand,
        cpu_cores: system.physical_core_count(),
        memory_total: system.total_memory(),
        memory_used,
        graphics_adapter: graphics.adapter,
        graphics_backend: graphics.backend,
    }
}

fn run_clipboard<Message: Send>(
    proxy: &mut Proxy<Message>,
    clipboard: &mut Clipboard,
    requests: core::Clipboard,
    window: window::Id,
) {
    for kind in requests.reads {
        let proxy = proxy.clone();

        clipboard.read(kind, move |result| {
            proxy.send_action(Action::Event {
                window,
                event: core::Event::Clipboard(core::clipboard::Event::Read(result.map(Arc::new))),
            });
        });
    }

    if let Some(content) = requests.write {
        let proxy = proxy.clone();

        clipboard.write(content, move |result| {
            proxy.send_action(Action::Event {
                window,
                event: core::Event::Clipboard(core::clipboard::Event::Written(result)),
            });
        });
    }
}
