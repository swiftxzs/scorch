//! Every setting the mouse keeps in its flash, and how each one is encoded.
//!
//! Layout recovered from the original app: `FunctionSet::Set*` fills a
//! settings struct and `HIDUsb.dll!ProtocolDataUpdate` writes each changed
//! field to a fixed flash address. Single-byte values are stored as
//! `value, 0x55 - value`; 4-byte records end in `0x55 - sum(first three)`.
//! Option values come from the app's `Language/en.json`.

use serde::{Deserialize, Serialize};

/// DPI range of the 3950 sensor, from the vendor `Config.ini`
/// (`DPIRange = 50,30000,50,30100,42000,100,0x11`): 50-DPI steps up to
/// `FINE_DPI_MAX`, then 100-DPI steps (step mode `0x11`) up to `MAX_WRITE_DPI`.
pub const MAX_WRITE_DPI: u32 = 42_000;
pub const FINE_DPI_MAX: u32 = 30_000;
pub const DPI_SLOTS: usize = 8;
pub const BUTTONS: usize = 5;

/// Bytes `0x00..FLASH_LEN` hold every setting below.
pub const FLASH_LEN: usize = 0xC1;

mod addr {
    pub const REPORT_RATE: usize = 0x00;
    pub const STAGE_COUNT: usize = 0x02;
    pub const ACTIVE_STAGE: usize = 0x04;
    pub const FPS_20K: usize = 0x08;
    pub const LOD: usize = 0x0A;
    pub const DPI_TABLE: usize = 0x0C;
    pub const DPI_COLORS: usize = 0x2C;
    pub const BUTTONS: usize = 0x60;
    pub const KEY_RESPONSE: usize = 0xA9;
    /// The original IGNIX app calls this "light off time"; the Vortex app
    /// shows it as the mouse sleep time (confirmed by changing it there).
    pub const SLEEP_TIME: usize = 0xAD;
    pub const MOTION_SYNC: usize = 0xAB;
    pub const ANGLE_SNAP: usize = 0xAF;
    pub const RIPPLE: usize = 0xB1;
    pub const PERFORMANCE: usize = 0xB5;
    pub const PERFORMANCE_TIME: usize = 0xB7;
    pub const SENSOR_MODE: usize = 0xB9;
    pub const ANGLE: usize = 0xBD;
    pub const ANGLE_ENABLED: usize = 0xBF;
}

pub const POLLING_RATES: [u16; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];

/// (label, stored value) for lift-off distance.
pub const LOD_OPTIONS: [(&str, u8); 3] = [("0.7 mm", 3), ("1 mm", 1), ("2 mm", 2)];

/// (label, stored value) for the sensor mode. "Corded" (`SENSOR_MODE_CORDED`)
/// is chosen by the mouse itself when wired, so it is not offered as a writable choice.
pub const SENSOR_MODES: [(&str, u8); 2] = [("LP · power saving", 0), ("HP · high performance", 1)];
pub const SENSOR_MODE_CORDED: u8 = 2;

pub fn sensor_mode_label(mode: u8) -> &'static str {
    if mode == SENSOR_MODE_CORDED {
        return "Corded (wired)";
    }
    SENSOR_MODES
        .iter()
        .find(|(_, v)| *v == mode)
        .map_or("Custom", |(l, _)| *l)
}

/// "Highest performance" duration, stored in 10-second units. The ten
/// choices of the original app (`Sensor::on_PerformanceOpen_currentIndexChanged`).
pub const PERFORMANCE_TIMES: [(&str, u8); 10] = [
    ("10 s", 1),
    ("30 s", 3),
    ("1 min", 6),
    ("2 min", 12),
    ("3 min", 18),
    ("5 min", 30),
    ("10 min", 60),
    ("15 min", 90),
    ("35 min", 210),
    ("40 min", 240),
];

/// Idle time before the mouse sleeps, in 10-second units.
pub const SLEEP_TIMES: [(&str, u8); 8] = [
    ("10 s", 1),
    ("30 s", 3),
    ("1 min", 6),
    ("2 min", 12),
    ("3 min", 18),
    ("5 min", 30),
    ("10 min", 60),
    ("15 min", 90),
];

pub const MAX_KEY_RESPONSE_MS: u8 = 15;
pub const ANGLE_RANGE: std::ops::RangeInclusive<i8> = -30..=30;

/// A button function: `[kind, hi, lo]` as the mouse stores it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct KeyFn(pub [u8; 3]);

/// Functions offered for a button. Values from `en.json` `KeyOptions`.
pub const BUTTON_FUNCTIONS: [(&str, KeyFn); 14] = [
    ("Left click", KeyFn([0x01, 0x01, 0x00])),
    ("Right click", KeyFn([0x01, 0x02, 0x00])),
    ("Wheel click", KeyFn([0x01, 0x04, 0x00])),
    ("Back", KeyFn([0x01, 0x08, 0x00])),
    ("Forward", KeyFn([0x01, 0x10, 0x00])),
    ("DPI cycle", KeyFn([0x02, 0x01, 0x00])),
    ("DPI +", KeyFn([0x02, 0x02, 0x00])),
    ("DPI −", KeyFn([0x02, 0x03, 0x00])),
    ("Scroll up", KeyFn([0x0B, 0x01, 0x00])),
    ("Scroll down", KeyFn([0x0B, 0x02, 0x00])),
    ("Scroll left", KeyFn([0x03, 0x01, 0x00])),
    ("Scroll right", KeyFn([0x03, 0x02, 0x00])),
    ("Polling rate switch", KeyFn([0x07, 0x00, 0x00])),
    ("Disabled", KeyFn([0x00, 0x00, 0x00])),
];

pub const LEFT_CLICK: KeyFn = KeyFn([0x01, 0x01, 0x00]);

/// Physical buttons in flash order, with what they do out of the box.
pub const BUTTON_NAMES: [&str; BUTTONS] = [
    "Left button",
    "Right button",
    "Wheel button",
    "Side button (rear)",
    "Side button (front)",
];

impl KeyFn {
    pub fn label(self) -> String {
        BUTTON_FUNCTIONS
            .iter()
            .find(|(_, f)| *f == self)
            .map(|(name, _)| (*name).to_owned())
            .unwrap_or_else(|| {
                format!(
                    "Custom ({:02X} {:02X} {:02X})",
                    self.0[0], self.0[1], self.0[2]
                )
            })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Stage {
    pub x: u32,
    pub y: u32,
    pub color: [u8; 3],
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MouseConfig {
    pub polling: u16,
    /// All eight slots; the first `stage_count` are in use.
    pub stages: [Stage; DPI_SLOTS],
    pub stage_count: usize,
    pub active_stage: usize,
    pub buttons: [KeyFn; BUTTONS],
    pub key_response_ms: u8,
    pub sensor_mode: u8,
    pub lod: u8,
    pub performance: bool,
    pub performance_time: u8,
    pub ripple: bool,
    pub angle_snap: bool,
    pub motion_sync: bool,
    pub fps_20k: bool,
    pub angle: i8,
    pub sleep_time: u8,
    /// Stronger radio link. Kept by the receiver, not in the mouse's flash,
    /// so `decode`/`writes_from` leave it alone.
    pub long_range: bool,
}

impl Default for MouseConfig {
    /// The values the mouse ships with.
    fn default() -> Self {
        let colors = [
            [0xff, 0x00, 0x00],
            [0x00, 0xff, 0x00],
            [0x00, 0x00, 0xff],
            [0xff, 0xff, 0x00],
            [0x00, 0xff, 0xff],
            [0xff, 0x00, 0xff],
            [0xff, 0x00, 0xff],
            [0xff, 0x00, 0xff],
        ];
        let dpi = [800, 1600, 3200, 6400, 8000, 12_800, 12_800, 12_800];
        Self {
            polling: 1000,
            stages: std::array::from_fn(|i| Stage {
                x: dpi[i],
                y: dpi[i],
                color: colors[i],
            }),
            stage_count: 6,
            active_stage: 1,
            buttons: std::array::from_fn(|i| BUTTON_FUNCTIONS[i].1),
            key_response_ms: 0,
            sensor_mode: 0,
            lod: 1,
            performance: true,
            performance_time: 6,
            ripple: false,
            angle_snap: false,
            motion_sync: true,
            fps_20k: false,
            angle: 0,
            sleep_time: 6,
            long_range: false,
        }
    }
}

impl MouseConfig {
    pub fn active_dpi(&self) -> (u32, u32) {
        let s = self.stages[self.active_stage.min(DPI_SLOTS - 1)];
        (s.x, s.y)
    }

    pub fn levels(&self) -> Vec<u32> {
        self.stages[..self.stage_count]
            .iter()
            .map(|s| s.x)
            .collect()
    }

    /// Decode the settings area. `flash` must hold at least `FLASH_LEN` bytes.
    pub fn decode(flash: &[u8]) -> Result<Self, String> {
        if flash.len() < FLASH_LEN {
            return Err("settings memory read was short".to_owned());
        }
        let byte = |at: usize| checked(flash[at], flash[at + 1]);
        let record = |at: usize| -> Result<[u8; 3], String> {
            let r = [flash[at], flash[at + 1], flash[at + 2]];
            if record_check(r) == flash[at + 3] {
                Ok(r)
            } else {
                Err(format!(
                    "settings record at 0x{at:02x} failed its check byte"
                ))
            }
        };

        let stage_count = (byte(addr::STAGE_COUNT)? as usize).clamp(1, DPI_SLOTS);
        let mut stages = [Stage {
            x: 0,
            y: 0,
            color: [0; 3],
        }; DPI_SLOTS];
        for (i, stage) in stages.iter_mut().enumerate() {
            let slot = &flash[addr::DPI_TABLE + 4 * i..addr::DPI_TABLE + 4 * i + 4];
            (stage.x, stage.y) = decode_dpi(slot)?;
            stage.color = record(addr::DPI_COLORS + 4 * i)?;
        }
        let mut buttons = [KeyFn([0; 3]); BUTTONS];
        for (i, button) in buttons.iter_mut().enumerate() {
            *button = KeyFn(record(addr::BUTTONS + 4 * i)?);
        }
        let raw_angle = byte(addr::ANGLE)? as i8;
        let angle_enabled = byte(addr::ANGLE_ENABLED)? != 0;
        Ok(Self {
            polling: polling_hz(byte(addr::REPORT_RATE)?).unwrap_or(0),
            stages,
            stage_count,
            active_stage: (byte(addr::ACTIVE_STAGE)? as usize).min(stage_count - 1),
            buttons,
            key_response_ms: byte(addr::KEY_RESPONSE)?,
            sensor_mode: byte(addr::SENSOR_MODE)?,
            lod: byte(addr::LOD)?,
            performance: byte(addr::PERFORMANCE)? != 0,
            performance_time: byte(addr::PERFORMANCE_TIME)?,
            ripple: byte(addr::RIPPLE)? != 0,
            angle_snap: byte(addr::ANGLE_SNAP)? != 0,
            motion_sync: byte(addr::MOTION_SYNC)? != 0,
            fps_20k: byte(addr::FPS_20K)? != 0,
            angle: if angle_enabled { raw_angle } else { 0 },
            sleep_time: byte(addr::SLEEP_TIME)?,
            long_range: false,
        })
    }

    /// Check every value is valid (used for saved profiles and standalone checks).
    pub fn validate(&self) -> Result<(), String> {
        if !POLLING_RATES.contains(&self.polling) {
            return Err(format!("unsupported polling rate {} Hz", self.polling));
        }
        if !(1..=DPI_SLOTS).contains(&self.stage_count) || self.active_stage >= self.stage_count {
            return Err("invalid DPI stage selection".to_owned());
        }
        for stage in &self.stages {
            if !(50..=MAX_WRITE_DPI).contains(&stage.x) || !(50..=MAX_WRITE_DPI).contains(&stage.y)
            {
                return Err(format!("DPI must be between 50 and {MAX_WRITE_DPI}"));
            }
        }
        if !self.buttons.contains(&LEFT_CLICK) {
            return Err("one button must stay Left click".to_owned());
        }
        if self.key_response_ms > MAX_KEY_RESPONSE_MS {
            return Err(format!("key response must be 0–{MAX_KEY_RESPONSE_MS} ms"));
        }
        if !LOD_OPTIONS.iter().any(|(_, v)| *v == self.lod) {
            return Err("unsupported lift-off distance".to_owned());
        }
        if !SENSOR_MODES.iter().any(|(_, v)| *v == self.sensor_mode)
            && self.sensor_mode != SENSOR_MODE_CORDED
        {
            return Err("unsupported sensor mode".to_owned());
        }
        if self.performance_time == 0 {
            return Err("performance time can't be zero".to_owned());
        }
        if self.sleep_time == 0 {
            return Err("sleep time can't be zero".to_owned());
        }
        if !ANGLE_RANGE.contains(&self.angle) {
            return Err("angle must be between −30° and +30°".to_owned());
        }
        Ok(())
    }

    /// Flash writes that turn `old` into `self`, each as `(address, bytes)`.
    /// Only changed values are included; untouched firmware values (such as
    /// Corded sensor mode while wired) do not block unrelated edits.
    pub fn writes_from(&self, old: &MouseConfig) -> Result<Vec<(usize, Vec<u8>)>, String> {
        if !(1..=DPI_SLOTS).contains(&self.stage_count) || self.active_stage >= self.stage_count {
            return Err("invalid DPI stage selection".to_owned());
        }
        if !self.buttons.contains(&LEFT_CLICK) {
            return Err("one button must stay Left click".to_owned());
        }
        if self.polling != old.polling && !POLLING_RATES.contains(&self.polling) {
            return Err(format!("unsupported polling rate {} Hz", self.polling));
        }
        for (i, (new, was)) in self.stages.iter().zip(&old.stages).enumerate() {
            let active = i < self.stage_count;
            let changed = (new.x, new.y) != (was.x, was.y);
            if (active || changed)
                && (!(50..=MAX_WRITE_DPI).contains(&new.x)
                    || !(50..=MAX_WRITE_DPI).contains(&new.y))
            {
                return Err(format!("DPI must be between 50 and {MAX_WRITE_DPI}"));
            }
        }
        if self.key_response_ms != old.key_response_ms && self.key_response_ms > MAX_KEY_RESPONSE_MS
        {
            return Err(format!("key response must be 0–{MAX_KEY_RESPONSE_MS} ms"));
        }
        if self.lod != old.lod && !LOD_OPTIONS.iter().any(|(_, v)| *v == self.lod) {
            return Err("unsupported lift-off distance".to_owned());
        }
        if self.sensor_mode != old.sensor_mode
            && self.sensor_mode != SENSOR_MODE_CORDED
            && !SENSOR_MODES.iter().any(|(_, v)| *v == self.sensor_mode)
        {
            return Err("unsupported sensor mode".to_owned());
        }
        if self.performance_time != old.performance_time && self.performance_time == 0 {
            return Err("performance time can't be zero".to_owned());
        }
        if self.sleep_time != old.sleep_time && self.sleep_time == 0 {
            return Err("sleep time can't be zero".to_owned());
        }
        if self.angle != old.angle && !ANGLE_RANGE.contains(&self.angle) {
            return Err("angle must be between −30° and +30°".to_owned());
        }

        let mut out = Vec::new();
        let mut byte = |at: usize, new: u8, was: u8| {
            if new != was {
                out.push((at, vec![new, 0x55u8.wrapping_sub(new)]));
            }
        };
        let rate = |hz| polling_code(hz).unwrap_or(0);
        if self.polling != old.polling {
            byte(addr::REPORT_RATE, rate(self.polling), rate(old.polling));
        }
        byte(
            addr::STAGE_COUNT,
            self.stage_count as u8,
            old.stage_count as u8,
        );
        byte(
            addr::ACTIVE_STAGE,
            self.active_stage as u8,
            old.active_stage as u8,
        );
        byte(addr::FPS_20K, self.fps_20k as u8, old.fps_20k as u8);
        byte(addr::LOD, self.lod, old.lod);
        byte(
            addr::KEY_RESPONSE,
            self.key_response_ms,
            old.key_response_ms,
        );
        byte(addr::SLEEP_TIME, self.sleep_time, old.sleep_time);
        byte(
            addr::MOTION_SYNC,
            self.motion_sync as u8,
            old.motion_sync as u8,
        );
        byte(
            addr::ANGLE_SNAP,
            self.angle_snap as u8,
            old.angle_snap as u8,
        );
        byte(addr::RIPPLE, self.ripple as u8, old.ripple as u8);
        byte(
            addr::PERFORMANCE,
            self.performance as u8,
            old.performance as u8,
        );
        byte(
            addr::PERFORMANCE_TIME,
            self.performance_time,
            old.performance_time,
        );
        // Never write Corded mode (firmware sets it automatically when wired).
        if self.sensor_mode != SENSOR_MODE_CORDED {
            byte(addr::SENSOR_MODE, self.sensor_mode, old.sensor_mode);
        }
        if self.angle != old.angle {
            // The original app always marks the angle as set alongside it.
            byte(addr::ANGLE, self.angle as u8, old.angle as u8);
            byte(addr::ANGLE_ENABLED, 1, 0);
        }

        for (i, (new, was)) in self.stages.iter().zip(&old.stages).enumerate() {
            if (new.x, new.y) != (was.x, was.y) {
                let slot = encode_dpi(round_dpi(new.x)?, round_dpi(new.y)?);
                out.push((addr::DPI_TABLE + 4 * i, slot.to_vec()));
            }
            if new.color != was.color {
                out.push((addr::DPI_COLORS + 4 * i, record_bytes(new.color)));
            }
        }
        for (i, (new, was)) in self.buttons.iter().zip(&old.buttons).enumerate() {
            if new != was {
                out.push((addr::BUTTONS + 4 * i, record_bytes(new.0)));
            }
        }
        Ok(out)
    }
}

/// Flash values are stored as `value, 0x55 - value`.
pub fn checked(value: u8, check: u8) -> Result<u8, String> {
    if value.wrapping_add(check) == 0x55 {
        Ok(value)
    } else {
        Err("settings memory failed its check byte".to_owned())
    }
}

fn record_check(r: [u8; 3]) -> u8 {
    0x55u8
        .wrapping_sub(r[0])
        .wrapping_sub(r[1])
        .wrapping_sub(r[2])
}

fn record_bytes(r: [u8; 3]) -> Vec<u8> {
    vec![r[0], r[1], r[2], record_check(r)]
}

/// Report-rate codes, from `Sensor::SlotUpDataReportRate`.
pub fn polling_hz(code: u8) -> Option<u16> {
    Some(match code {
        0x08 => 125,
        0x04 => 250,
        0x02 => 500,
        0x01 => 1000,
        0x10 => 2000,
        0x20 => 4000,
        0x40 => 8000,
        _ => return None,
    })
}

pub fn polling_code(hz: u16) -> Option<u8> {
    Some(match hz {
        125 => 0x08,
        250 => 0x04,
        500 => 0x02,
        1000 => 0x01,
        2000 => 0x10,
        4000 => 0x20,
        8000 => 0x40,
        _ => return None,
    })
}

/// One DPI slot: `x_lo, y_lo, ex, check`, as `Sensor::WriteDPI` in the
/// original app builds it for the 3950 sensor. Each nibble of `ex` is one
/// axis (low = X, high = Y): bits 0-1 are the step mode (0 = 50 DPI,
/// 1 or 2 = 100 DPI, 3 = 200 DPI) and bits 2-3 the high bits of the step
/// count. DPI = `(count + 1) * step`.
pub fn decode_dpi(e: &[u8]) -> Result<(u32, u32), String> {
    if e.len() < 4 || record_check([e[0], e[1], e[2]]) != e[3] {
        return Err("DPI slot failed its check byte".to_owned());
    }
    let axis = |lo: u8, nibble: u8| {
        let count = lo as u32 | ((nibble >> 2) as u32 & 0x03) << 8;
        let step = match nibble & 0x03 {
            0 => 50,
            3 => 200,
            _ => 100,
        };
        (count + 1) * step
    };
    Ok((axis(e[0], e[2] & 0x0F), axis(e[1], e[2] >> 4)))
}

/// Inverse of `decode_dpi` for values `round_dpi` accepts: 50-DPI steps up
/// to `FINE_DPI_MAX`, then mode 1 (100-DPI steps), as the original app does.
pub fn encode_dpi(x: u32, y: u32) -> [u8; 4] {
    let axis = |d: u32| {
        let d = d.clamp(50, MAX_WRITE_DPI);
        let (mode, step) = if d > FINE_DPI_MAX {
            (1u8, 100)
        } else {
            (0u8, 50)
        };
        let count = d / step - 1;
        (count as u8, mode | ((count >> 8) as u8 & 0x03) << 2)
    };
    let ((lx, nx), (ly, ny)) = (axis(x), axis(y));
    let ex = nx | ny << 4;
    let chk = 0x55u8.wrapping_sub(lx).wrapping_sub(ly).wrapping_sub(ex);
    [lx, ly, ex, chk]
}

/// Snap to a value the sensor stores: 50-DPI steps up to `FINE_DPI_MAX`,
/// 100-DPI steps above it.
pub fn round_dpi(dpi: u32) -> Result<u32, String> {
    if dpi > MAX_WRITE_DPI {
        return Err(format!("DPI can't be above {MAX_WRITE_DPI}"));
    }
    let step = if dpi > FINE_DPI_MAX { 100 } else { 50 };
    Ok(((dpi + step / 2) / step * step).clamp(50, MAX_WRITE_DPI))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flash 0x00..0xE3 read from the user's mouse; the vendor app showed
    /// the values asserted below.
    const DUMP: &str = "084d064f01540055005501540f0f00371d1d001b3f3f00d76f6f00779f9f0017a3a355baa3a355baa3a355baff00005600ff00560000ff56ffff005700ffff57ff00ff57ff00ff57ff00ff57025380d503520055ff00ff57005580d5035200550101005301020052010400500108004c011000440201005200000055020300500700004e08040049040a0344000000550000005500000055000000550000005501ff00ff080846005500550154064f0055005500550154064f00550a4b0055005500550000803f960000803f960000803f960000803f96005501540000005500550055";

    fn dump() -> Vec<u8> {
        (0..DUMP.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&DUMP[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn decodes_the_users_mouse() {
        let c = MouseConfig::decode(&dump()).unwrap();
        assert_eq!(c.polling, 125);
        assert_eq!(c.levels(), vec![800, 1500, 3200, 5600, 8000, 42000]);
        assert_eq!(c.active_stage, 1);
        assert_eq!(c.stages[0].color, [0xff, 0, 0]);
        assert_eq!(c.stages[5].color, [0xff, 0, 0xff]);
        let labels: Vec<String> = c.buttons.iter().map(|b| b.label()).collect();
        assert_eq!(
            labels,
            [
                "Left click",
                "Right click",
                "Wheel click",
                "Back",
                "Forward"
            ]
        );
        assert_eq!(c.key_response_ms, 0);
        assert_eq!((c.sensor_mode, c.lod), (0, 1)); // LP, 1 mm
        assert!(c.performance);
        assert_eq!(c.performance_time, 6); // 1 min
        assert!(c.motion_sync && !c.ripple && !c.angle_snap && !c.fps_20k);
        assert_eq!(c.angle, 0);
        assert_eq!(c.sleep_time, 6); // 1 min
    }

    #[test]
    fn unchanged_config_writes_nothing() {
        let c = MouseConfig::decode(&dump()).unwrap();
        assert!(c.writes_from(&c).unwrap().is_empty());
    }

    #[test]
    fn writes_only_what_changed() {
        let old = MouseConfig::decode(&dump()).unwrap();
        let mut new = old.clone();
        new.motion_sync = false;
        new.angle = -10;
        new.buttons[3] = KeyFn([0x02, 0x01, 0x00]);
        new.stages[2].color = [0x12, 0x34, 0x56];
        let writes = new.writes_from(&old).unwrap();
        assert_eq!(
            writes,
            vec![
                (0xAB, vec![0x00, 0x55]),
                (0xBD, vec![0xF6, 0x5F]),
                (0xBF, vec![0x01, 0x54]),
                (
                    0x34,
                    vec![0x12, 0x34, 0x56, 0x55u8.wrapping_sub(0x12 + 0x34 + 0x56)]
                ),
                (0x6C, vec![0x02, 0x01, 0x00, 0x52]),
            ]
        );
    }

    #[test]
    fn written_records_decode_back() {
        let old = MouseConfig::decode(&dump()).unwrap();
        let mut new = old.clone();
        new.polling = 1000;
        new.stage_count = 4;
        new.active_stage = 3;
        new.stages[3].x = 2000;
        new.stages[3].y = 2000;
        new.key_response_ms = 4;
        new.lod = 3;
        new.sensor_mode = 1;
        new.performance_time = 30;
        new.fps_20k = true;
        new.ripple = true;
        new.sleep_time = 30;
        let mut flash = dump();
        for (at, bytes) in new.writes_from(&old).unwrap() {
            flash[at..at + bytes.len()].copy_from_slice(&bytes);
        }
        let back = MouseConfig::decode(&flash).unwrap();
        assert_eq!(back, new);
    }

    #[test]
    fn refuses_unsafe_configs() {
        let old = MouseConfig::decode(&dump()).unwrap();
        let mut c = old.clone();
        c.buttons[0] = KeyFn([0x00, 0x00, 0x00]);
        assert!(c.writes_from(&old).is_err(), "no left click left");
        let mut c = old.clone();
        c.stages[0].x = 50_000;
        assert!(c.writes_from(&old).is_err(), "above the write limit");
        let mut c = old.clone();
        c.active_stage = 7;
        assert!(c.writes_from(&old).is_err());
    }

    #[test]
    fn dpi_encoding_round_trips() {
        assert_eq!(encode_dpi(2400, 2400), [0x2f, 0x2f, 0x00, 0xf7]);
        // The vendor's default top slot, as read from the user's mouse.
        assert_eq!(encode_dpi(42_000, 42_000), [0xa3, 0xa3, 0x55, 0xba]);
        assert_eq!(decode_dpi(&[0xa3, 0xa3, 0x55, 0xba]), Ok((42_000, 42_000)));
        // Corrupt check byte must fail.
        assert!(decode_dpi(&[0xa3, 0xa3, 0x55, 0x00]).is_err());
        // Sensor::WriteDPI for 3950: count = dpi / 50 - 1, high bits at 2-3 / 6-7.
        assert_eq!(encode_dpi(26_000, 26_000)[2], 0x88);
        for dpi in (50..=FINE_DPI_MAX)
            .step_by(50)
            .chain((30_100..=MAX_WRITE_DPI).step_by(100))
        {
            assert_eq!(round_dpi(dpi), Ok(dpi));
            assert_eq!(decode_dpi(&encode_dpi(dpi, dpi)), Ok((dpi, dpi)));
        }
        assert_eq!(decode_dpi(&encode_dpi(800, 30_500)), Ok((800, 30_500)));
        assert_eq!(round_dpi(30_040), Ok(30_000));
        assert_eq!(round_dpi(30_060), Ok(30_100));
    }

    #[test]
    fn wired_sensor_mode_does_not_block_writes() {
        let mut old = MouseConfig::decode(&dump()).unwrap();
        old.sensor_mode = SENSOR_MODE_CORDED;
        assert!(old.validate().is_ok());

        let mut new = old.clone();
        new.polling = 1000;
        let writes = new.writes_from(&old).unwrap();
        assert_eq!(writes, vec![(addr::REPORT_RATE, vec![0x01, 0x54])]);

        // Applying a wired-saved profile onto a wireless mouse skips SENSOR_MODE.
        let wireless_old = MouseConfig::decode(&dump()).unwrap();
        let writes = old.writes_from(&wireless_old).unwrap();
        assert!(writes.is_empty());
    }

    #[test]
    fn angle_disabled_decodes_zero() {
        let mut flash = dump();
        flash[addr::ANGLE] = (-10i8) as u8;
        flash[addr::ANGLE + 1] = 0x55u8.wrapping_sub(flash[addr::ANGLE]);
        // ANGLE_ENABLED stays 0 -> decoded angle must be 0.
        let c = MouseConfig::decode(&flash).unwrap();
        assert_eq!(c.angle, 0);

        // Enable angle -> decoded angle becomes -10.
        flash[addr::ANGLE_ENABLED] = 1;
        flash[addr::ANGLE_ENABLED + 1] = 0x54;
        let c = MouseConfig::decode(&flash).unwrap();
        assert_eq!(c.angle, -10);
    }

    #[test]
    fn polling_codes_round_trip() {
        assert_eq!(polling_code(1000), Some(0x01));
        assert_eq!(polling_code(8000), Some(0x40));
        assert_eq!(polling_code(300), None);
    }
}
