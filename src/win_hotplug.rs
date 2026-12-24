//! Pure-Rust Win32 `WM_DEVICECHANGE` listener for instant USB HID plug/unplug
//! notifications without polling.

#[cfg(windows)]
pub use win32::HotplugWatcher;

#[cfg(not(windows))]
pub struct HotplugWatcher;

#[cfg(not(windows))]
impl HotplugWatcher {
    pub fn start(_on_change: impl Fn() + Send + 'static) -> Option<Self> {
        None
    }
}

#[cfg(windows)]
mod win32 {
    use core::ffi::c_void;
    use core::mem::size_of;
    use core::ptr::{null, null_mut};
    use std::sync::mpsc;
    use std::thread::{self, JoinHandle};

    type Handle = *mut c_void;
    type Hwnd = *mut c_void;

    const HWND_MESSAGE: Hwnd = -3isize as Hwnd;
    const WM_CLOSE: u32 = 0x0010;
    const WM_DESTROY: u32 = 0x0002;
    const WM_DEVICECHANGE: u32 = 0x0219;
    const DBT_DEVICEARRIVAL: usize = 0x8000;
    const DBT_DEVICEREMOVECOMPLETE: usize = 0x8004;
    const DBT_DEVTYP_DEVICEINTERFACE: u32 = 5;
    const DEVICE_NOTIFY_WINDOW_HANDLE: u32 = 0;
    const GWLP_USERDATA: i32 = -21;

    /// `GUID_DEVINTERFACE_HID` = `{4D1E55B2-F16F-11CF-88CB-001111000030}`.
    const GUID_DEVINTERFACE_HID: Guid = Guid {
        data1: 0x4D1E_55B2,
        data2: 0xF16F,
        data3: 0x11CF,
        data4: [0x88, 0xCB, 0x00, 0x11, 0x11, 0x00, 0x00, 0x30],
    };

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    struct DevBroadcastDeviceinterfaceW {
        dbcc_size: u32,
        dbcc_devicetype: u32,
        dbcc_reserved: u32,
        dbcc_classguid: Guid,
        dbcc_name: u16,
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
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Handle;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassExW(wc: *const WndClassExW) -> u16;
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
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn PostMessageW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> i32;
        fn PostQuitMessage(exit_code: i32);
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, new_long: isize) -> isize;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn RegisterDeviceNotificationW(
            recipient: Handle,
            filter: *const c_void,
            flags: u32,
        ) -> Handle;
        fn UnregisterDeviceNotification(handle: Handle) -> i32;
    }

    struct WatcherState {
        cb: Box<dyn Fn() + Send>,
        notify: Handle,
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        w_param: usize,
        l_param: isize,
    ) -> isize {
        match msg {
            WM_DEVICECHANGE
                if w_param == DBT_DEVICEARRIVAL || w_param == DBT_DEVICEREMOVECOMPLETE =>
            {
                let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const WatcherState;
                if !ptr.is_null() {
                    unsafe {
                        ((*ptr).cb)();
                    }
                }
                1
            }
            WM_CLOSE => {
                unsafe {
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_DESTROY => {
                let ptr = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) } as *mut WatcherState;
                if !ptr.is_null() {
                    let state = unsafe { Box::from_raw(ptr) };
                    if !state.notify.is_null() {
                        unsafe {
                            UnregisterDeviceNotification(state.notify);
                        }
                    }
                }
                unsafe {
                    PostQuitMessage(0);
                }
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
        }
    }

    pub struct HotplugWatcher {
        hwnd_raw: usize,
        handle: Option<JoinHandle<()>>,
    }

    impl HotplugWatcher {
        pub fn start(on_change: impl Fn() + Send + 'static) -> Option<Self> {
            let (ready_tx, ready_rx) = mpsc::channel::<Option<usize>>();
            let cb: Box<dyn Fn() + Send> = Box::new(on_change);
            let handle = thread::Builder::new()
                .name("scorch-hotplug".to_owned())
                .spawn(move || {
                    let class_name: Vec<u16> = "ScorchHidHotplug\0".encode_utf16().collect();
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
                            HWND_MESSAGE,
                            null_mut(),
                            hinst,
                            null_mut(),
                        )
                    };
                    if hwnd.is_null() {
                        let _ = ready_tx.send(None);
                        return;
                    }
                    let state_ptr = Box::into_raw(Box::new(WatcherState {
                        cb,
                        notify: null_mut(),
                    }));
                    unsafe {
                        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
                    }
                    let filter = DevBroadcastDeviceinterfaceW {
                        dbcc_size: size_of::<DevBroadcastDeviceinterfaceW>() as u32,
                        dbcc_devicetype: DBT_DEVTYP_DEVICEINTERFACE,
                        dbcc_reserved: 0,
                        dbcc_classguid: GUID_DEVINTERFACE_HID,
                        dbcc_name: 0,
                    };
                    let notify = unsafe {
                        RegisterDeviceNotificationW(
                            hwnd,
                            (&filter as *const DevBroadcastDeviceinterfaceW).cast(),
                            DEVICE_NOTIFY_WINDOW_HANDLE,
                        )
                    };
                    if notify.is_null() {
                        unsafe {
                            DestroyWindow(hwnd);
                        }
                        let _ = ready_tx.send(None);
                        return;
                    }
                    unsafe {
                        (*state_ptr).notify = notify;
                    }
                    let _ = ready_tx.send(Some(hwnd as usize));

                    let mut msg: Msg = unsafe { core::mem::zeroed() };
                    loop {
                        let res = unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) };
                        if res > 0 {
                            unsafe {
                                DispatchMessageW(&msg);
                            }
                        } else {
                            if res < 0 {
                                unsafe {
                                    DestroyWindow(hwnd);
                                }
                            }
                            break;
                        }
                    }
                })
                .ok()?;

            let hwnd_raw = ready_rx.recv().ok()??;
            Some(Self {
                hwnd_raw,
                handle: Some(handle),
            })
        }
    }

    impl Drop for HotplugWatcher {
        fn drop(&mut self) {
            if self.hwnd_raw != 0 {
                unsafe {
                    PostMessageW(self.hwnd_raw as Hwnd, WM_CLOSE, 0, 0);
                }
            }
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }
}
