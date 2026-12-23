//! Windows bits: rounded corners, the animation setting and the date.
//! Other systems get sensible defaults.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const c_void, size: u32) -> i32;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, value: *mut c_void, ini: u32) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLocalTime(time: *mut [u16; 8]);
    }

    /// Windows 11 only; older versions ignore it.
    pub fn round_corners(window: &impl HasWindowHandle) {
        const CORNER_PREFERENCE: u32 = 33;
        static ROUND: u32 = 2;
        let Ok(handle) = window.window_handle() else {
            return;
        };
        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            // SAFETY: the handle is live and the value is a u32, as DWM expects.
            unsafe {
                DwmSetWindowAttribute(
                    win32.hwnd.get(),
                    CORNER_PREFERENCE,
                    (&raw const ROUND).cast(),
                    4,
                );
            }
        }
    }

    pub fn animations_enabled() -> bool {
        const GET_CLIENT_AREA_ANIMATION: u32 = 0x1042;
        let mut on: i32 = 1;
        // SAFETY: this action writes one BOOL to the pointer.
        let ok =
            unsafe { SystemParametersInfoW(GET_CLIENT_AREA_ANIMATION, 0, (&raw mut on).cast(), 0) };
        ok == 0 || on != 0
    }

    pub fn is_december() -> bool {
        let mut time = [0u16; 8];
        // SAFETY: SYSTEMTIME is eight u16s; the second is the month.
        unsafe { GetLocalTime(&raw mut time) };
        time[1] == 12
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn round_corners<T>(_window: &T) {}

    pub fn animations_enabled() -> bool {
        true
    }

    pub fn is_december() -> bool {
        true
    }
}

pub use imp::*;
