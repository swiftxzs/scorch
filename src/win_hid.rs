//! Pure-Rust Windows HID transport using Win32 `hid.dll`, `setupapi.dll`, and
//! `kernel32.dll` directly—no C `hidapi` library or C compiler required.

#[cfg(windows)]
pub use win32::{WinHidDevice, open_first};

#[cfg(not(windows))]
pub struct WinHidDevice;

#[cfg(not(windows))]
impl WinHidDevice {
    pub fn write(&mut self, _data: &[u8]) -> Result<usize, String> {
        Err("Windows HID is only available on Windows".to_owned())
    }

    pub fn read_timeout(&mut self, _buf: &mut [u8], _timeout_ms: u32) -> Result<usize, String> {
        Err("Windows HID is only available on Windows".to_owned())
    }
}

#[cfg(not(windows))]
pub fn open_first(
    _vid: u16,
    _pids: &[u16],
    _usage_page: u16,
) -> Result<(WinHidDevice, u16, String), String> {
    Err("Windows HID is only available on Windows".to_owned())
}

#[cfg(windows)]
mod win32 {
    use core::ffi::c_void;
    use core::mem::size_of;
    use core::ptr::{null, null_mut};

    type Handle = *mut c_void;

    const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
    const DIGCF_PRESENT: u32 = 0x0000_0002;
    const DIGCF_DEVICEINTERFACE: u32 = 0x0000_0010;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const OPEN_EXISTING: u32 = 3;
    const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;
    const ERROR_IO_PENDING: u32 = 997;
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 258;
    const HIDP_STATUS_SUCCESS: i32 = 0x0011_0000;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    struct SpDeviceInterfaceData {
        cb_size: u32,
        interface_class_guid: Guid,
        flags: u32,
        reserved: usize,
    }

    #[repr(C)]
    struct HiddAttributes {
        size: u32,
        vendor_id: u16,
        product_id: u16,
        version_number: u16,
    }

    #[repr(C)]
    struct HidpCaps {
        usage: u16,
        usage_page: u16,
        input_report_byte_length: u16,
        output_report_byte_length: u16,
        feature_report_byte_length: u16,
        reserved: [u16; 17],
        number_link_collection_nodes: u16,
        number_input_button_caps: u16,
        number_input_value_caps: u16,
        number_input_data_indices: u16,
        number_output_button_caps: u16,
        number_output_value_caps: u16,
        number_output_data_indices: u16,
        number_feature_button_caps: u16,
        number_feature_value_caps: u16,
        number_feature_data_indices: u16,
    }

    #[repr(C)]
    struct Overlapped {
        internal: usize,
        internal_high: usize,
        offset: u32,
        offset_high: u32,
        h_event: Handle,
    }

    #[link(name = "hid")]
    unsafe extern "system" {
        fn HidD_GetHidGuid(hid_guid: *mut Guid);
        fn HidD_GetAttributes(hid_device: Handle, attributes: *mut HiddAttributes) -> u8;
        fn HidD_GetPreparsedData(hid_device: Handle, preparsed_data: *mut *mut c_void) -> u8;
        fn HidD_FreePreparsedData(preparsed_data: *mut c_void) -> u8;
        fn HidD_GetSerialNumberString(
            hid_device: Handle,
            buffer: *mut c_void,
            buffer_length: u32,
        ) -> u8;
        fn HidP_GetCaps(preparsed_data: *mut c_void, capabilities: *mut HidpCaps) -> i32;
    }

    #[link(name = "setupapi")]
    unsafe extern "system" {
        fn SetupDiGetClassDevsW(
            class_guid: *const Guid,
            enumerator: *const u16,
            hwnd_parent: Handle,
            flags: u32,
        ) -> Handle;
        fn SetupDiEnumDeviceInterfaces(
            device_info_set: Handle,
            device_info_data: *const c_void,
            interface_class_guid: *const Guid,
            member_index: u32,
            device_interface_data: *mut SpDeviceInterfaceData,
        ) -> i32;
        fn SetupDiGetDeviceInterfaceDetailW(
            device_info_set: Handle,
            device_interface_data: *const SpDeviceInterfaceData,
            device_interface_detail_data: *mut c_void,
            device_interface_detail_data_size: u32,
            required_size: *mut u32,
            device_info_data: *mut c_void,
        ) -> i32;
        fn SetupDiDestroyDeviceInfoList(device_info_set: Handle) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateFileW(
            file_name: *const u16,
            desired_access: u32,
            share_mode: u32,
            security_attributes: *const c_void,
            creation_disposition: u32,
            flags_and_attributes: u32,
            template_file: Handle,
        ) -> Handle;
        fn ReadFile(
            file: Handle,
            buffer: *mut u8,
            bytes_to_read: u32,
            bytes_read: *mut u32,
            overlapped: *mut Overlapped,
        ) -> i32;
        fn WriteFile(
            file: Handle,
            buffer: *const u8,
            bytes_to_write: u32,
            bytes_written: *mut u32,
            overlapped: *mut Overlapped,
        ) -> i32;
        fn CreateEventW(
            security_attributes: *const c_void,
            manual_reset: i32,
            initial_state: i32,
            name: *const u16,
        ) -> Handle;
        fn ResetEvent(event: Handle) -> i32;
        fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
        fn GetOverlappedResult(
            file: Handle,
            overlapped: *mut Overlapped,
            bytes_transferred: *mut u32,
            wait: i32,
        ) -> i32;
        fn CancelIoEx(file: Handle, overlapped: *mut Overlapped) -> i32;
        fn CloseHandle(object: Handle) -> i32;
        fn GetLastError() -> u32;
    }

    struct OwnedHandle(Handle);

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    struct DevInfoSet(Handle);

    impl Drop for DevInfoSet {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                unsafe {
                    SetupDiDestroyDeviceInfoList(self.0);
                }
            }
        }
    }

    pub struct WinHidDevice {
        handle: OwnedHandle,
        read_event: OwnedHandle,
        write_event: OwnedHandle,
        input_len: usize,
        output_len: usize,
        read_buf: Vec<u8>,
        write_buf: Vec<u8>,
    }

    // SAFETY: WinHidDevice owns its Win32 handles exclusively and is only used
    // from one thread at a time (moved into the background HID worker thread).
    unsafe impl Send for WinHidDevice {}

    impl WinHidDevice {
        pub fn write(&mut self, data: &[u8]) -> Result<usize, String> {
            if data.len() > self.output_len {
                return Err(format!(
                    "HID output report too large ({} bytes, device expects at most {})",
                    data.len(),
                    self.output_len
                ));
            }
            self.write_buf.fill(0);
            self.write_buf[..data.len()].copy_from_slice(data);

            unsafe {
                ResetEvent(self.write_event.0);
            }
            let mut ov = Overlapped {
                internal: 0,
                internal_high: 0,
                offset: 0,
                offset_high: 0,
                h_event: self.write_event.0,
            };
            let mut written: u32 = 0;
            // Overlapped WriteFile must pass NULL for lpNumberOfBytesWritten
            // and retrieve the count through GetOverlappedResult.
            let ok = unsafe {
                WriteFile(
                    self.handle.0,
                    self.write_buf.as_ptr(),
                    self.output_len as u32,
                    null_mut(),
                    &mut ov,
                )
            };
            if ok != 0 {
                let res = unsafe { GetOverlappedResult(self.handle.0, &mut ov, &mut written, 1) };
                return if res != 0 {
                    Ok(written as usize)
                } else {
                    let e = unsafe { GetLastError() };
                    Err(format!("WriteFile overlapped failed (Win32 error {e})"))
                };
            }
            let err = unsafe { GetLastError() };
            if err != ERROR_IO_PENDING {
                return Err(format!("WriteFile failed (Win32 error {err})"));
            }
            let wait = unsafe { WaitForSingleObject(self.write_event.0, 500) };
            if wait == WAIT_OBJECT_0 {
                let res = unsafe { GetOverlappedResult(self.handle.0, &mut ov, &mut written, 1) };
                if res != 0 {
                    Ok(written as usize)
                } else {
                    let e = unsafe { GetLastError() };
                    Err(format!("WriteFile overlapped failed (Win32 error {e})"))
                }
            } else {
                unsafe {
                    CancelIoEx(self.handle.0, &mut ov);
                    let _ = GetOverlappedResult(self.handle.0, &mut ov, &mut written, 1);
                }
                Err("WriteFile timed out".to_owned())
            }
        }

        pub fn read_timeout(&mut self, buf: &mut [u8], timeout_ms: u32) -> Result<usize, String> {
            unsafe {
                ResetEvent(self.read_event.0);
            }
            let mut ov = Overlapped {
                internal: 0,
                internal_high: 0,
                offset: 0,
                offset_high: 0,
                h_event: self.read_event.0,
            };
            let mut read: u32 = 0;
            // Overlapped ReadFile must pass NULL for lpNumberOfBytesRead and
            // retrieve the count through GetOverlappedResult.
            let ok = unsafe {
                ReadFile(
                    self.handle.0,
                    self.read_buf.as_mut_ptr(),
                    self.input_len as u32,
                    null_mut(),
                    &mut ov,
                )
            };
            if ok != 0 {
                let res = unsafe { GetOverlappedResult(self.handle.0, &mut ov, &mut read, 1) };
                if res != 0 {
                    let n = (read as usize).min(buf.len());
                    buf[..n].copy_from_slice(&self.read_buf[..n]);
                    return Ok(n);
                }
                let e = unsafe { GetLastError() };
                return Err(format!("ReadFile overlapped failed (Win32 error {e})"));
            }
            let err = unsafe { GetLastError() };
            if err != ERROR_IO_PENDING {
                return Err(format!("ReadFile failed (Win32 error {err})"));
            }
            match unsafe { WaitForSingleObject(self.read_event.0, timeout_ms) } {
                WAIT_OBJECT_0 => {
                    let res = unsafe { GetOverlappedResult(self.handle.0, &mut ov, &mut read, 1) };
                    if res != 0 {
                        let n = (read as usize).min(buf.len());
                        buf[..n].copy_from_slice(&self.read_buf[..n]);
                        Ok(n)
                    } else {
                        let e = unsafe { GetLastError() };
                        Err(format!("ReadFile overlapped failed (Win32 error {e})"))
                    }
                }
                WAIT_TIMEOUT => {
                    unsafe {
                        CancelIoEx(self.handle.0, &mut ov);
                        let res = GetOverlappedResult(self.handle.0, &mut ov, &mut read, 1);
                        if res != 0 && read > 0 {
                            let n = (read as usize).min(buf.len());
                            buf[..n].copy_from_slice(&self.read_buf[..n]);
                            return Ok(n);
                        }
                    }
                    Ok(0)
                }
                _ => {
                    unsafe {
                        CancelIoEx(self.handle.0, &mut ov);
                        let _ = GetOverlappedResult(self.handle.0, &mut ov, &mut read, 1);
                    }
                    Err("ReadFile wait failed".to_owned())
                }
            }
        }
    }

    struct Match {
        path: Vec<u16>,
        pid: u16,
        input_len: usize,
        output_len: usize,
        serial: String,
    }

    /// Find and open the first present HID interface matching `vid`, one of
    /// `pids` (in priority order), and `usage_page`.
    pub fn open_first(
        vid: u16,
        pids: &[u16],
        usage_page: u16,
    ) -> Result<(WinHidDevice, u16, String), String> {
        let mut hid_guid = Guid::default();
        unsafe {
            HidD_GetHidGuid(&mut hid_guid);
        }

        let dev_info = unsafe {
            SetupDiGetClassDevsW(
                &hid_guid,
                null(),
                null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            )
        };
        if dev_info == INVALID_HANDLE_VALUE || dev_info.is_null() {
            return Err("SetupDiGetClassDevsW failed".to_owned());
        }
        let dev_info = DevInfoSet(dev_info);

        let mut candidates: Vec<Match> = Vec::new();
        let mut index = 0u32;
        loop {
            let mut iface = SpDeviceInterfaceData {
                cb_size: size_of::<SpDeviceInterfaceData>() as u32,
                interface_class_guid: Guid::default(),
                flags: 0,
                reserved: 0,
            };
            let ok = unsafe {
                SetupDiEnumDeviceInterfaces(dev_info.0, null(), &hid_guid, index, &mut iface)
            };
            if ok == 0 {
                break;
            }
            index += 1;

            let Some(path) = device_path(dev_info.0, &iface) else {
                continue;
            };
            if let Some(m) = probe(&path, vid, pids, usage_page) {
                candidates.push(m);
            }
        }

        // Try matching interfaces in PID priority order, falling back across
        // all candidates if an interface cannot be opened.
        let mut last_err: Option<String> = None;
        for &pid in pids {
            for chosen in candidates.iter().filter(|c| c.pid == pid) {
                let raw = unsafe {
                    CreateFileW(
                        chosen.path.as_ptr(),
                        GENERIC_READ | GENERIC_WRITE,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        null(),
                        OPEN_EXISTING,
                        FILE_FLAG_OVERLAPPED,
                        null_mut(),
                    )
                };
                if raw == INVALID_HANDLE_VALUE || raw.is_null() {
                    let err = unsafe { GetLastError() };
                    last_err = Some(format!("could not open HID device (Win32 error {err})"));
                    continue;
                }
                let handle = OwnedHandle(raw);
                let read_event = create_event()?;
                let write_event = create_event()?;
                let dev = WinHidDevice {
                    handle,
                    read_event,
                    write_event,
                    input_len: chosen.input_len,
                    output_len: chosen.output_len,
                    read_buf: vec![0u8; chosen.input_len],
                    write_buf: vec![0u8; chosen.output_len],
                };
                return Ok((dev, chosen.pid, chosen.serial.clone()));
            }
        }

        Err(last_err.unwrap_or_else(|| "no VortexSeries IGNIX dongle or mouse found".to_owned()))
    }

    fn create_event() -> Result<OwnedHandle, String> {
        let ev = unsafe { CreateEventW(null(), 1, 0, null()) };
        if ev.is_null() {
            return Err("CreateEventW failed".to_owned());
        }
        Ok(OwnedHandle(ev))
    }

    fn device_path(dev_info: Handle, iface: &SpDeviceInterfaceData) -> Option<Vec<u16>> {
        let mut required: u32 = 0;
        unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                iface,
                null_mut(),
                0,
                &mut required,
                null_mut(),
            );
        }
        if required <= 4 || required > 4096 {
            return None;
        }
        // Use a u32 buffer so the allocation meets SP_DEVICE_INTERFACE_DETAIL_DATA_W
        // 4-byte alignment requirements.
        let mut buf = vec![0u32; (required as usize).div_ceil(4)];
        // Win32 SP_DEVICE_INTERFACE_DETAIL_DATA_W cbSize is 8 on 64-bit, 6 on 32-bit.
        buf[0] = if cfg!(target_pointer_width = "64") {
            8
        } else {
            6
        };
        let ok = unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                dev_info,
                iface,
                buf.as_mut_ptr().cast(),
                required,
                null_mut(),
                null_mut(),
            )
        };
        if ok == 0 {
            return None;
        }
        let byte_len = (required as usize).saturating_sub(4);
        let mut path = Vec::with_capacity(byte_len / 2 + 1);
        for &word in &buf[1..] {
            let b = word.to_ne_bytes();
            path.push(u16::from_ne_bytes([b[0], b[1]]));
            path.push(u16::from_ne_bytes([b[2], b[3]]));
        }
        path.truncate(byte_len / 2);
        if let Some(nul) = path.iter().position(|&c| c == 0) {
            path.truncate(nul + 1);
        } else {
            path.push(0);
        }
        Some(path)
    }

    fn probe(path: &[u16], vid: u16, pids: &[u16], usage_page: u16) -> Option<Match> {
        // Desired access = 0 allows querying attributes/caps without exclusive locks.
        let raw = unsafe {
            CreateFileW(
                path.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        if raw == INVALID_HANDLE_VALUE || raw.is_null() {
            return None;
        }
        let handle = OwnedHandle(raw);

        let mut attrs = HiddAttributes {
            size: size_of::<HiddAttributes>() as u32,
            vendor_id: 0,
            product_id: 0,
            version_number: 0,
        };
        if unsafe { HidD_GetAttributes(handle.0, &mut attrs) } == 0 {
            return None;
        }
        if attrs.vendor_id != vid || !pids.contains(&attrs.product_id) {
            return None;
        }

        let mut preparsed: *mut c_void = null_mut();
        if unsafe { HidD_GetPreparsedData(handle.0, &mut preparsed) } == 0 || preparsed.is_null() {
            return None;
        }
        let mut caps: HidpCaps = unsafe { core::mem::zeroed() };
        let status = unsafe { HidP_GetCaps(preparsed, &mut caps) };
        unsafe {
            HidD_FreePreparsedData(preparsed);
        }
        if status != HIDP_STATUS_SUCCESS
            || caps.usage_page != usage_page
            || caps.input_report_byte_length < 17
            || caps.output_report_byte_length < 17
        {
            return None;
        }

        let mut serial_buf = [0u16; 128];
        let serial = if unsafe {
            HidD_GetSerialNumberString(
                handle.0,
                serial_buf.as_mut_ptr().cast(),
                (serial_buf.len() * 2) as u32,
            )
        } != 0
        {
            let len = serial_buf
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(serial_buf.len());
            String::from_utf16_lossy(&serial_buf[..len])
        } else {
            String::new()
        };

        Some(Match {
            path: path.to_vec(),
            pid: attrs.product_id,
            input_len: caps.input_report_byte_length as usize,
            output_len: caps.output_report_byte_length as usize,
            serial,
        })
    }
}
