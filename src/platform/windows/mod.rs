use std::iter::once;
use std::sync::mpsc::{Receiver, channel};

use crate::Event;
use crate::platform::event_channel;
use crate::platform::windows::window::wndproc;

use super::Platform;
use super::window::WindowConfig;

mod window;
pub(crate) use window::WindowsWindow;

use windows::Win32::Foundation::{HMODULE, RECT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DispatchMessageW,
    MSG, PM_REMOVE, PeekMessageW, RegisterClassW, SW_SHOW, ShowWindow, TranslateMessage,
    WINDOW_EX_STYLE, WM_QUIT, WNDCLASSW, WS_OVERLAPPEDWINDOW,
};
use windows::core::{PWSTR, w};

pub(crate) struct WindowsPlatform {
    hinstance: HMODULE,
    event_receiver: Receiver<Event>,
}

impl Platform for WindowsPlatform {
    type Window = WindowsWindow;

    fn new() -> Self {
        let hinstance =
            unsafe { GetModuleHandleW(None) }.expect("Failed to get module handle for app");

        let (sender, receiver) = channel::<Event>();
        event_channel::set_event_sender(sender);

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance.into(),
            lpszClassName: w!("SWR_Window"),
            ..Default::default()
        };

        let atom = unsafe { RegisterClassW(&wc) };
        assert!(atom != 0, "Failed to register window class");

        Self {
            hinstance,
            event_receiver: receiver,
        }
    }

    fn create_window(&mut self, config: &WindowConfig) -> Self::Window {
        let mut title: Vec<u16> = config.title.encode_utf16().chain(once(0)).collect();

        // Calculate window size for desired client size
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: config.width as i32,
            bottom: config.height as i32,
        };
        unsafe {
            AdjustWindowRectEx(&mut rect, WS_OVERLAPPEDWINDOW, false, WINDOW_EX_STYLE(0))
                .expect("Failed to adjust window rect");
        }

        let window_width = rect.right - rect.left;
        let window_height = rect.bottom - rect.top;
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("SWR_Window"),
                PWSTR::from_raw(title.as_mut_ptr()),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                window_width,
                window_height,
                None,
                None,
                Some(self.hinstance.into()),
                None,
            )
            .expect("Failed to create window with CreateWindowExW")
        };

        unsafe { _ = ShowWindow(hwnd, SW_SHOW) };

        Self::Window::new(hwnd)
    }

    fn poll_event(&mut self) -> Option<Event> {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    event_channel::send_event(Event::Quit);
                    break;
                }
                _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        self.event_receiver.try_recv().ok()
    }
}
