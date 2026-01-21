use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, GetDC, RGBQUAD, ReleaseDC, SRCCOPY,
        StretchDIBits,
    },
    UI::WindowsAndMessaging::{DefWindowProcW, PostQuitMessage, WM_DESTROY, WM_SIZE},
};

use crate::{
    Event,
    platform::{event_channel::send_event, window::PlatformWindow},
    renderer::Framebuffer,
};

pub(crate) struct WindowsWindow {
    #[allow(dead_code)]
    hwnd: HWND,
}

impl WindowsWindow {
    pub(crate) fn new(hwnd: HWND) -> Self {
        Self { hwnd }
    }

    pub(crate) fn present(&self, fb: &Framebuffer) {
        let hdc = unsafe { GetDC(Some(self.hwnd)) };
        let bitmap_info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: fb.width() as i32,
                biHeight: -(fb.height() as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [RGBQUAD::default(); 1],
        };

        unsafe {
            StretchDIBits(
                hdc,
                0,
                0,
                fb.width() as i32,
                fb.height() as i32,
                0,
                0,
                fb.width() as i32,
                fb.height() as i32,
                Some(fb.pixels_raw().as_ptr() as *const _),
                &bitmap_info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }

        unsafe {
            ReleaseDC(Some(self.hwnd), hdc);
        }
    }
}

impl PlatformWindow for WindowsWindow {}

pub(crate) unsafe extern "system" fn wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        WM_SIZE => {
            let width = (lparam.0 & 0xFFFF) as u32;
            let height = ((lparam.0 >> 16) & 0xFFFF) as u32;
            send_event(Event::WindowResized {
                w: width,
                h: height,
            });
        }
        _ => unsafe {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        },
    };

    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
