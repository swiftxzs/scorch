//! Windows 11 Mica backdrop: the desktop wallpaper shows faintly through the
//! window, as in File Explorer or NanaZip. Older Windows ignores it and the
//! app draws its normal solid background.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Whether the system accepted the backdrop. When false the theme stays opaque.
pub fn apply(window: &impl HasWindowHandle) -> bool {
    #[cfg(windows)]
    {
        let Ok(handle) = window.window_handle() else {
            return false;
        };
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return false;
        };
        win32::apply_mica(win.hwnd.get() as *mut core::ffi::c_void)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        false
    }
}

#[cfg(windows)]
mod win32 {
    use core::ffi::c_void;

    #[repr(C)]
    struct Margins {
        left: i32,
        right: i32,
        top: i32,
        bottom: i32,
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            attr: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
        fn DwmExtendFrameIntoClientArea(hwnd: *mut c_void, margins: *const Margins) -> i32;
    }

    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
    /// DWMSBT_MAINWINDOW: Mica.
    const DWMSBT_MAINWINDOW: i32 = 2;

    pub fn apply_mica(hwnd: *mut c_void) -> bool {
        let dark: i32 = 1;
        let kind = DWMSBT_MAINWINDOW;
        // Whole client area is "frame", so the backdrop shows behind it.
        let margins = Margins {
            left: -1,
            right: -1,
            top: -1,
            bottom: -1,
        };
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark as *const i32).cast(),
                4,
            );
            // Fails (non-zero) before Windows 11 22H2. Only extend the glass
            // frame into the client area once the system backdrop is accepted,
            // so Windows 10 / Win11 21H2 keep a normal opaque client surface.
            let backdrop_ok = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&kind as *const i32).cast(),
                4,
            ) == 0;
            backdrop_ok && DwmExtendFrameIntoClientArea(hwnd, &margins) == 0
        }
    }
}
