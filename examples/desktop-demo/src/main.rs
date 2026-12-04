//! Desktop build of the Miuix component gallery demo.
//!
//! The UI is shared with `examples/android-demo`; this binary simply provides
//! a native entry point so the same demo can run on Windows/macOS/Linux.

#[path = "../../android-demo/src/lib.rs"]
mod demo;

fn main() -> iced::Result {
    demo::run()
}
