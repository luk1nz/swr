pub(crate) mod event_channel;
pub(crate) mod window;

#[cfg(target_os = "windows")]
mod windows;

pub(crate) use window::PlatformWindow;

pub(crate) trait Platform: 'static + Sized {
    type Window: PlatformWindow;

    fn new() -> Self;
    fn create_window(&mut self, config: &WindowConfig) -> Self::Window;
    fn poll_event(&mut self) -> Option<Event>;
}

#[cfg(target_os = "windows")]
pub(crate) use windows::WindowsPlatform as NativePlatform;
#[cfg(target_os = "windows")]
pub(crate) use windows::WindowsWindow as NativeWindow;

use crate::Event;
use crate::platform::window::WindowConfig;
