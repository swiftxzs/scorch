//! Pure-Rust Windows system tray icon (`Shell_NotifyIconW`) with live battery
//! tooltip and low-battery Windows notifications.

#[cfg(windows)]
pub use win32::TrayIcon;

#[cfg(not(windows))]
pub struct TrayIcon;

#[cfg(not(windows))]
impl TrayIcon {
    pub fn new(_rgba_64: &[u8]) -> Option<Self> {
        None
    }
    pub fn set_tooltip(&mut self, _text: &str) {}
    pub fn notify_low_battery(&mut self, _percent: u8) {}
}

#[cfg(windows)]
mod win32 {
    use core::ffi::c_void;
    use core::mem::size_of;
    use core::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicU32, Ordering};

    type Handle = *mut c_void;
    type Hwnd = *mut c_void;

    const WM_DESTROY: u32 = 0x0002;
    const GWLP_USERDATA: i32 = -21;
    const NIM_ADD: u32 = 0x0000_0000;
    const NIM_MODIFY: u32 = 0x0000_0001;
    const NIM_DELETE: u32 = 0x0000_0002;
    const NIF_ICON: u32 = 0x0000_0002;
    const NIF_TIP: u32 = 0x0000_0004;
    const NIF_INFO: u32 = 0x0000_0010;
    const NIIF_WARNING: u32 = 0x0000_0002;

    static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: Handle,
        h_icon: Handle,
        h_cursor: Handle,
        hbr_background: Handle,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: Handle,
    }

    #[repr(C)]
    struct NotifyIconDataW {
        cb_size: u32,
        h_wnd: Hwnd,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        h_icon: Handle,
        sz_tip: [u16; 128],
        dw_state: u32,
        dw_state_mask: u32,
        sz_info: [u16; 256],
        u_timeout_or_version: u32,
        sz_info_title: [u16; 64],
        dw_info_flags: u32,
        guid_item: Guid,
        h_balloon_icon: Handle,
    }

    #[repr(C)]
    struct IconInfo {
        f_icon: i32,
        x_hotspot: u32,
        y_hotspot: u32,
        hbm_mask: Handle,
        hbm_color: Handle,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Handle;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassExW(wc: *const WndClassExW) -> u16;
        fn RegisterWindowMessageW(name: *const u16) -> u32;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: Handle,
            instance: Handle,
            param: *mut c_void,
        ) -> Hwnd;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, new_long: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn CreateIconIndirect(piconinfo: *const IconInfo) -> Handle;
        fn DestroyIcon(hicon: Handle) -> i32;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateBitmap(
            width: i32,
            height: i32,
            planes: u32,
            bit_count: u32,
            bits: *const c_void,
        ) -> Handle;
        fn DeleteObject(obj: Handle) -> i32;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NotifyIconDataW) -> i32;
    }

    struct TrayState {
        hicon: Handle,
        tip: [u16; 128],
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        w_param: usize,
        l_param: isize,
    ) -> isize {
        let taskbar_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
        if taskbar_msg != 0 && msg == taskbar_msg {
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const TrayState;
            if !ptr.is_null() {
                let state = unsafe { &*ptr };
                let mut nid = base_nid(hwnd, state.hicon);
                nid.u_flags = NIF_ICON | NIF_TIP;
                nid.sz_tip = state.tip;
                unsafe {
                    Shell_NotifyIconW(NIM_ADD, &nid);
                }
            }
            return 0;
        }
        if msg == WM_DESTROY {
            let ptr = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) } as *mut TrayState;
            if !ptr.is_null() {
                unsafe {
                    drop(Box::from_raw(ptr));
                }
            }
            return 0;
        }
        unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
    }

    pub struct TrayIcon {
        hwnd: Hwnd,
        hicon: Handle,
        last_tip: String,
    }

    impl TrayIcon {
        pub fn new(rgba_64: &[u8]) -> Option<Self> {
            // Create the icon before the window so failure cannot leak an HWND.
            let hicon = create_hicon_from_rgba(rgba_64, 64, 64)?;

            if TASKBAR_CREATED_MSG.load(Ordering::Relaxed) == 0 {
                let msg_name: Vec<u16> = "TaskbarCreated\0".encode_utf16().collect();
                let msg = unsafe { RegisterWindowMessageW(msg_name.as_ptr()) };
                if msg != 0 {
                    TASKBAR_CREATED_MSG.store(msg, Ordering::Relaxed);
                }
            }

            let class_name: Vec<u16> = "ScorchTrayWindow\0".encode_utf16().collect();
            let hinst = unsafe { GetModuleHandleW(null()) };
            let wc = WndClassExW {
                cb_size: size_of::<WndClassExW>() as u32,
                style: 0,
                lpfn_wnd_proc: wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinst,
                h_icon: null_mut(),
                h_cursor: null_mut(),
                hbr_background: null_mut(),
                lpsz_menu_name: null(),
                lpsz_class_name: class_name.as_ptr(),
                h_icon_sm: null_mut(),
            };
            unsafe {
                RegisterClassExW(&wc);
            }

            // Use a hidden top-level window (not HWND_MESSAGE) so Explorer's
            // TaskbarCreated broadcast reaches wnd_proc after shell restarts.
            let hwnd = unsafe {
                CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    null(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    null_mut(),
                    null_mut(),
                    hinst,
                    null_mut(),
                )
            };
            if hwnd.is_null() {
                unsafe {
                    DestroyIcon(hicon);
                }
                return None;
            }

            let mut tip = [0u16; 128];
            write_utf16(&mut tip, "Scorch");
            let state_ptr = Box::into_raw(Box::new(TrayState { hicon, tip }));
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
            }

            let mut nid = base_nid(hwnd, hicon);
            nid.u_flags = NIF_ICON | NIF_TIP;
            nid.sz_tip = tip;
            if unsafe { Shell_NotifyIconW(NIM_ADD, &nid) } == 0 {
                unsafe {
                    DestroyWindow(hwnd);
                    DestroyIcon(hicon);
                }
                return None;
            }
            Some(Self {
                hwnd,
                hicon,
                last_tip: "Scorch".to_owned(),
            })
        }

        pub fn set_tooltip(&mut self, text: &str) {
            if self.last_tip == text {
                return;
            }
            self.last_tip = text.to_owned();
            let mut nid = base_nid(self.hwnd, self.hicon);
            nid.u_flags = NIF_TIP;
            write_utf16(&mut nid.sz_tip, text);
            let ptr = unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) } as *mut TrayState;
            if !ptr.is_null() {
                unsafe {
                    (*ptr).tip = nid.sz_tip;
                }
            }
            unsafe {
                Shell_NotifyIconW(NIM_MODIFY, &nid);
            }
        }

        pub fn notify_low_battery(&mut self, percent: u8) {
            let mut nid = base_nid(self.hwnd, self.hicon);
            nid.u_flags = NIF_INFO;
            nid.dw_info_flags = NIIF_WARNING;
            write_utf16(&mut nid.sz_info_title, "Scorch · Low Battery");
            write_utf16(
                &mut nid.sz_info,
                &format!("Mouse battery is at {percent}%. Connect USB cable to charge."),
            );
            unsafe {
                Shell_NotifyIconW(NIM_MODIFY, &nid);
            }
        }
    }

    impl Drop for TrayIcon {
        fn drop(&mut self) {
            let nid = base_nid(self.hwnd, self.hicon);
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &nid);
                if !self.hwnd.is_null() {
                    DestroyWindow(self.hwnd);
                }
                if !self.hicon.is_null() {
                    DestroyIcon(self.hicon);
                }
            }
        }
    }

    fn base_nid(hwnd: Hwnd, hicon: Handle) -> NotifyIconDataW {
        NotifyIconDataW {
            cb_size: size_of::<NotifyIconDataW>() as u32,
            h_wnd: hwnd,
            u_id: 1,
            u_flags: 0,
            u_callback_message: 0,
            h_icon: hicon,
            sz_tip: [0; 128],
            dw_state: 0,
            dw_state_mask: 0,
            sz_info: [0; 256],
            u_timeout_or_version: 0,
            sz_info_title: [0; 64],
            dw_info_flags: 0,
            guid_item: Guid {
                data1: 0,
                data2: 0,
                data3: 0,
                data4: [0; 8],
            },
            h_balloon_icon: null_mut(),
        }
    }

    fn write_utf16(dst: &mut [u16], text: &str) {
        dst.fill(0);
        let max = dst.len().saturating_sub(1);
        for (slot, unit) in dst.iter_mut().take(max).zip(text.encode_utf16()) {
            *slot = unit;
        }
    }

    fn create_hicon_from_rgba(rgba: &[u8], w: i32, h: i32) -> Option<Handle> {
        if rgba.len() < (w * h * 4) as usize {
            return None;
        }
        // Windows 32bpp bitmaps use BGRA byte order.
        let mut bgra = Vec::with_capacity(rgba.len());
        for px in rgba.as_chunks::<4>().0 {
            bgra.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
        let hbm_color = unsafe { CreateBitmap(w, h, 1, 32, bgra.as_ptr().cast()) };
        if hbm_color.is_null() {
            return None;
        }
        let mask = vec![0u8; ((w * h) / 8) as usize];
        let hbm_mask = unsafe { CreateBitmap(w, h, 1, 1, mask.as_ptr().cast()) };
        if hbm_mask.is_null() {
            unsafe {
                DeleteObject(hbm_color);
            }
            return None;
        }
        let info = IconInfo {
            f_icon: 1,
            x_hotspot: 0,
            y_hotspot: 0,
            hbm_mask,
            hbm_color,
        };
        let hicon = unsafe { CreateIconIndirect(&info) };
        unsafe {
            DeleteObject(hbm_color);
            DeleteObject(hbm_mask);
        }
        if hicon.is_null() { None } else { Some(hicon) }
    }
}
