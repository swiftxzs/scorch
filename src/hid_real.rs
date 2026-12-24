//! Backend for the real IGNIX mouse (Compx dongle, USB 3554:F517).
//!
//! Protocol recovered from the vendor `HIDUsb.dll` and checked against the
//! live device. All traffic goes over the vendor collection with usage page
//! 0xFF02, which carries 17-byte reports:
//!
//! ```text
//! [0]  0x08            report id
//! [1]  command         0x03 online, 0x04 battery, 0x07 write flash,
//!                      0x08 read flash, 0x12 version
//! [2..=4]              flash address (big endian, read flash only)
//! [5]  length          bytes read or written (flash, max 10)
//! [6..16]              payload
//! [16] checksum        0x55 - sum(bytes[0..16])
//! ```
//!
//! Settings and their flash addresses live in `crate::mouse`. The mouse
//! echoes each write; every write is then read back and compared, and the
//! whole settings area is re-read afterwards.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::hid::HidBackend;
use crate::mouse::{self, MouseConfig};
use crate::win_hid::{self, WinHidDevice};

pub const VID: u16 = 0x3554;
pub const PID_WIRELESS: u16 = 0xF517;
pub const PID_WIRED: u16 = 0xF515;
/// Wireless dongle first, then the wired product id from the vendor config.
pub const PIDS: [u16; 2] = [PID_WIRELESS, PID_WIRED];
const USAGE_PAGE: u16 = 0xFF02;
const REPORT_LEN: usize = 17;
const REPLY_TIMEOUT_MS: u32 = 150;
/// Sends per request when no reply comes back. The vendor DLL also sends up
/// to three times (`FUN_1000a780`: one try plus two retries, 100 ms each);
/// every command is idempotent, flash writes included.
const SEND_ATTEMPTS: usize = 3;

const CMD_ONLINE: u8 = 0x03;
const CMD_BATTERY: u8 = 0x04;
const CMD_WRITE_FLASH: u8 = 0x07;
const CMD_READ_FLASH: u8 = 0x08;
const CMD_VERSION: u8 = 0x12;
/// Receiver radio mode (`UsbFinder_Get/SetLongRangeMode`): reply byte 6.
const CMD_SET_LONG_RANGE: u8 = 0x16;
const CMD_GET_LONG_RANGE: u8 = 0x17;

/// Battery voltage (mV) for 0%, 5%, ... 100%, from the vendor `Config.ini`.
const BATTERY_CURVE: [u16; 21] = [
    3050, 3170, 3230, 3300, 3600, 3660, 3720, 3760, 3800, 3840, 3880, 3920, 3940, 3960, 3980, 4000,
    4020, 4040, 4060, 4080, 4110,
];

pub const MOUSE_NAME: &str = "VortexSeries IGNIX Xtreme F7 Extreme";
pub const MANUFACTURER: &str = "VortexSeries";

pub struct RealDevice {
    dev: WinHidDevice,
    name: String,
    /// Opened through the 2.4 GHz receiver rather than the cable.
    wireless: bool,
    firmware: String,
    serial: String,
    connected: bool,
    battery: u8,
    battery_mv: u16,
    config: MouseConfig,
    /// Whether `config` holds a full read of the mouse.
    loaded: bool,
    last_error: Option<String>,
    /// The handle failed (receiver or cable unplugged); reopen before use.
    lost: bool,
    /// The mouse went away since the last full read, so re-read everything
    /// when it answers again (it may have been changed elsewhere meanwhile).
    stale: bool,
    /// Signalled when the worker is shutting down so retry loops abort quickly.
    stop: Arc<AtomicBool>,
}

impl RealDevice {
    pub fn wireless(&self) -> bool {
        self.wireless
    }

    pub fn lost(&self) -> bool {
        self.lost
    }

    /// Find and open the vendor channel of a connected VortexSeries IGNIX dongle or mouse.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open() -> Result<Self, String> {
        Self::open_with_stop(Arc::new(AtomicBool::new(false)))
    }

    pub fn open_with_stop(stop: Arc<AtomicBool>) -> Result<Self, String> {
        let (dev, pid, serial) = win_hid::open_first(VID, &PIDS, USAGE_PAGE)?;
        let wireless = pid == PID_WIRELESS;
        let mut device = Self {
            dev,
            name: MOUSE_NAME.to_owned(),
            wireless,
            firmware: "unknown".to_owned(),
            serial,
            connected: false,
            battery: 0,
            battery_mv: 0,
            config: MouseConfig::default(),
            loaded: false,
            last_error: None,
            lost: false,
            stale: false,
            stop,
        };
        device.refresh(true);
        Ok(device)
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn battery_mv(&self) -> u16 {
        self.battery_mv
    }

    /// False until the settings have been read from the mouse once.
    pub fn loaded(&self) -> bool {
        self.loaded
    }

    /// Re-read everything from the mouse. Never writes settings.
    /// When `probe_wired` is true and the 2.4 GHz dongle reports the mouse
    /// offline, checks whether the mouse is attached directly over USB cable.
    pub fn refresh(&mut self, probe_wired: bool) {
        if self.stop.load(Ordering::Relaxed) {
            return;
        }
        if self.lost && !self.reopen() {
            return;
        }
        match self.read_all(probe_wired) {
            Ok(()) => self.last_error = None,
            Err(err) => {
                if self.connected || self.loaded {
                    self.stale = true;
                }
                self.connected = false;
                self.last_error = Some(err);
            }
        }
    }

    /// Look for the receiver or cable again after the handle failed.
    /// Returns true when a fresh handle is open.
    fn reopen(&mut self) -> bool {
        match win_hid::open_first(VID, &PIDS, USAGE_PAGE) {
            Ok((dev, pid, serial)) => {
                self.dev = dev;
                self.wireless = pid == PID_WIRELESS;
                self.serial = serial;
                self.lost = false;
                self.stale = true;
                true
            }
            Err(_) => {
                self.connected = false;
                self.last_error =
                    Some("Receiver or cable unplugged. Plug it back in to reconnect.".to_owned());
                false
            }
        }
    }

    fn read_all(&mut self, probe_wired: bool) -> Result<(), String> {
        let mut online = self.request(CMD_ONLINE, &[])?;
        self.connected = online[6] > 0;
        if !self.connected && self.wireless && probe_wired {
            // The 2.4 GHz receiver stays enumerated while the user plugs the
            // mouse in over USB; switch cleanly to the wired HID interface.
            if let Ok((dev, _pid, serial)) = win_hid::open_first(VID, &[PID_WIRED], USAGE_PAGE) {
                self.dev = dev;
                self.wireless = false;
                self.serial = serial;
                self.lost = false;
                self.stale = true;
                online = self.request(CMD_ONLINE, &[])?;
                self.connected = online[6] > 0;
            }
        }
        if !self.connected {
            return Err(if self.wireless {
                "Dongle connected, but the mouse is asleep or switched off.".to_owned()
            } else {
                "Mouse is connected over USB but not responding yet.".to_owned()
            });
        }

        let battery = self.request(CMD_BATTERY, &[])?;
        self.battery_mv = u16::from_be_bytes([battery[8], battery[9]]);
        self.battery = battery_percent(self.battery_mv);

        // Cheap poll: report rate, stage count and active stage change from
        // the mouse's own buttons. Anything else only changes when we write.
        let head = self.read_flash(0, 6)?;
        let polling = mouse::polling_hz(mouse::checked(head[0], head[1])?).unwrap_or(0);
        let count = mouse::checked(head[2], head[3])? as usize;
        let active = mouse::checked(head[4], head[5])? as usize;
        if !self.loaded || self.stale || count != self.config.stage_count {
            self.reload()?;
        } else {
            self.config.polling = polling;
            self.config.active_stage = active.min(count.max(1) - 1);
        }
        Ok(())
    }

    /// Read the whole settings area and firmware version.
    fn reload(&mut self) -> Result<(), String> {
        if let Ok(version) = self.request(CMD_VERSION, &[]) {
            self.firmware = format!("{}.{}", version[6], version[7]);
        }
        let flash = self.read_flash(0, mouse::FLASH_LEN)?;
        let mut config = MouseConfig::decode(&flash)?;
        config.long_range = self.request(CMD_GET_LONG_RANGE, &[])?[6] != 0;
        self.config = config;
        self.loaded = true;
        self.stale = false;
        Ok(())
    }

    fn read_flash(&mut self, addr: u32, len: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(len);
        while out.len() < len {
            if self.stop.load(Ordering::Relaxed) {
                return Err("shutting down".to_owned());
            }
            let at = addr + out.len() as u32;
            let n = (len - out.len()).min(10);
            let [_, a2, a3, a4] = at.to_be_bytes();
            let reply = self.request(CMD_READ_FLASH, &[a2, a3, a4, n as u8])?;
            if reply[2..5] != [a2, a3, a4] {
                return Err(format!("flash reply for wrong address at 0x{at:04x}"));
            }
            out.extend_from_slice(&reply[6..6 + n]);
        }
        Ok(out)
    }

    /// Write `data` (value bytes plus their check byte) and confirm it by
    /// reading the same bytes back.
    fn write_flash(&mut self, addr: usize, data: &[u8]) -> Result<(), String> {
        if !self.connected {
            return Err("mouse is asleep or switched off; move it and try again".to_owned());
        }
        if data.len() > 10 {
            return Err(format!("flash write too large ({} bytes)", data.len()));
        }
        let [_, a2, a3, a4] = (addr as u32).to_be_bytes();
        let mut args = [0u8; 14];
        args[0] = a2;
        args[1] = a3;
        args[2] = a4;
        args[3] = data.len() as u8;
        args[4..4 + data.len()].copy_from_slice(data);
        let echo = self.request(CMD_WRITE_FLASH, &args[..4 + data.len()])?;
        if echo[6..6 + data.len()] != *data {
            return Err(format!("mouse did not accept the write at 0x{addr:04x}"));
        }
        let back = self.read_flash(addr as u32, data.len())?;
        if back != data {
            return Err(format!("read-back mismatch at 0x{addr:04x}"));
        }
        Ok(())
    }

    /// Send one request and wait for the matching reply.
    fn request(&mut self, cmd: u8, args: &[u8]) -> Result<[u8; REPORT_LEN], String> {
        if args.len() > REPORT_LEN - 3 {
            return Err(format!(
                "command 0x{cmd:02x} payload too large ({} bytes)",
                args.len()
            ));
        }
        let mut pkt = [0u8; REPORT_LEN];
        pkt[0] = 0x08;
        pkt[1] = cmd;
        pkt[2..2 + args.len()].copy_from_slice(args);
        pkt[16] = checksum(&pkt[..16]);

        // Drop a bounded number of stale input (button/status) reports before asking.
        let mut scratch = [0u8; 64];
        for _ in 0..64 {
            if !matches!(self.dev.read_timeout(&mut scratch, 0), Ok(n) if n > 0) {
                break;
            }
        }

        for _ in 0..SEND_ATTEMPTS {
            if self.stop.load(Ordering::Relaxed) {
                return Err("shutting down".to_owned());
            }
            if let Some(reply) = self.send_once(&pkt)? {
                return Ok(reply);
            }
        }
        Err(format!("no reply to command 0x{cmd:02x}"))
    }

    /// Write `pkt` once and wait for its reply; `None` on timeout.
    fn send_once(&mut self, pkt: &[u8; REPORT_LEN]) -> Result<Option<[u8; REPORT_LEN]>, String> {
        let cmd = pkt[1];
        if let Err(e) = self.dev.write(pkt) {
            self.lost = true;
            return Err(format!("write failed: {e}"));
        }
        let deadline = Instant::now() + Duration::from_millis(REPLY_TIMEOUT_MS as u64 * 2);
        while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
            if self.stop.load(Ordering::Relaxed) {
                return Err("shutting down".to_owned());
            }
            let wait_ms = (remaining.as_millis() as u32).clamp(1, REPLY_TIMEOUT_MS);
            let mut buf = [0u8; 64];
            let n = match self.dev.read_timeout(&mut buf, wait_ms) {
                Ok(n) => n,
                Err(e) => {
                    self.lost = true;
                    return Err(format!("read failed: {e}"));
                }
            };
            // Flash replies must also match the address (another program
            // talking to the mouse can interleave replies).
            let same_addr =
                !matches!(cmd, CMD_READ_FLASH | CMD_WRITE_FLASH) || buf[2..5] == pkt[2..5];
            if n >= REPORT_LEN && buf[0] == 0x08 && buf[1] == cmd && same_addr {
                let mut reply = [0u8; REPORT_LEN];
                reply.copy_from_slice(&buf[..REPORT_LEN]);
                if checksum(&reply[..16]) != reply[16] {
                    return Err(format!("bad checksum on reply to 0x{cmd:02x}"));
                }
                return Ok(Some(reply));
            }
        }
        Ok(None)
    }
}

fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0x55u8, |acc, b| acc.wrapping_sub(*b))
}

/// Flash values are stored as `value, 0x55 - value`.
fn battery_percent(mv: u16) -> u8 {
    if mv <= BATTERY_CURVE[0] {
        return 0;
    }
    for i in 1..BATTERY_CURVE.len() {
        let (lo, hi) = (BATTERY_CURVE[i - 1], BATTERY_CURVE[i]);
        if mv <= hi {
            let frac = (mv - lo) as f32 / (hi - lo) as f32;
            return (((i - 1) as f32 + frac) * 5.0).round() as u8;
        }
    }
    100
}

impl HidBackend for RealDevice {
    fn name(&self) -> &str {
        &self.name
    }
    fn firmware(&self) -> &str {
        &self.firmware
    }
    fn serial(&self) -> &str {
        &self.serial
    }
    fn connected(&self) -> bool {
        self.connected
    }
    fn battery(&self) -> u8 {
        self.battery
    }
    fn config(&self) -> &MouseConfig {
        &self.config
    }
    fn apply(&mut self, new: &MouseConfig) -> Result<(), String> {
        if !self.loaded {
            return Err("the mouse's settings haven't been read yet; wake it first".to_owned());
        }
        let writes = new.writes_from(&self.config)?;
        let mut result = Ok(());
        if new.long_range != self.config.long_range {
            let mode = new.long_range as u8;
            match self.request(CMD_SET_LONG_RANGE, &[0, 0, 0, 0x0A, mode]) {
                Ok(reply) if reply[6] == mode => {}
                Ok(_) => result = Err("receiver did not accept long distance mode".to_owned()),
                Err(err) => result = Err(err),
            }
        }
        if result.is_ok() {
            for (addr, bytes) in &writes {
                if let Err(err) = self.write_flash(*addr, bytes) {
                    result = Err(err);
                    break;
                }
            }
        }
        // Show what the mouse really holds, even after a partial failure.
        let reload_res = self.reload();
        match (result, reload_res) {
            (Err(write_err), _) => Err(write_err),
            (Ok(()), Err(reload_err)) => Err(reload_err),
            (Ok(()), Ok(())) => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_matches_captured_packets() {
        let online = [0x08, 0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(checksum(&online), 0x4a);
        let reply = hex("08030000000101752f0d00000000000097");
        assert_eq!(checksum(&reply[..16]), reply[16]);
    }

    #[test]
    fn battery_matches_vendor_dll() {
        // The DLL reported 69% for 3977 mV.
        assert_eq!(battery_percent(3977), 69);
    }

    /// Talks to the real mouse: changes polling and the active DPI slot,
    /// reads them back, then restores the originals.
    /// Run with `cargo test live_round_trip -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs the real mouse; only reads"]
    fn live_read_only() {
        let mut dev = RealDevice::open().expect("open");
        for _ in 0..20 {
            if dev.connected() && dev.loaded() {
                break;
            }
            std::thread::sleep(Duration::from_millis(700));
            dev.refresh(true);
        }
        assert!(dev.loaded(), "mouse asleep: {:?}", dev.last_error());
        let c = dev.config();
        println!("stages: {:?}", c.levels());
        println!("config: {c:?}");
        assert!(
            c.stages
                .iter()
                .all(|s| (50..=mouse::MAX_WRITE_DPI).contains(&s.x))
        );
    }

    #[test]
    #[ignore = "needs the IGNIX mouse awake and connected"]
    fn live_round_trip() {
        let mut dev = RealDevice::open().expect("open");
        for _ in 0..20 {
            if dev.connected() && dev.loaded() {
                break;
            }
            std::thread::sleep(Duration::from_millis(700));
            dev.refresh(true);
        }
        assert!(dev.connected(), "mouse asleep: {:?}", dev.last_error());
        let before = dev.config().clone();
        let mut test = before.clone();
        test.polling = if before.polling == 500 { 1000 } else { 500 };
        test.motion_sync = !before.motion_sync;
        test.sleep_time = if before.sleep_time == 30 { 6 } else { 30 };
        test.long_range = !before.long_range;
        let changed = dev.apply(&test);
        let seen = dev.config().clone();
        println!(
            "before: {before:?}
seen:   {seen:?}"
        );
        dev.apply(&before).expect("restore");
        changed.expect("test write");
        assert_eq!(seen, test);
        assert_eq!(dev.config(), &before);
    }

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }
}
