//! HID boundary. `Device` picks the real mouse (see `hid_real`) when one is
//! connected, otherwise an in-process mock that records writes.

use crate::hid_real::RealDevice;
use crate::mouse::MouseConfig;

pub use crate::mouse::POLLING_RATES;

pub trait HidBackend {
    fn name(&self) -> &str;
    fn firmware(&self) -> &str;
    fn serial(&self) -> &str;
    fn connected(&self) -> bool;
    fn battery(&self) -> u8;
    /// Every setting as last read from the mouse.
    fn config(&self) -> &MouseConfig;
    /// Write whatever differs between `config()` and `new`.
    fn apply(&mut self, new: &MouseConfig) -> Result<(), String>;
    fn download_macro(&mut self, name: &str, steps: usize) -> Result<(), String>;

    /// DPI of the active stage.
    fn dpi(&self) -> (u32, u32) {
        self.config().active_dpi()
    }
    /// DPI of every stage in use.
    fn dpi_levels(&self) -> Vec<u32> {
        self.config().levels()
    }
    fn dpi_index(&self) -> usize {
        self.config().active_stage
    }
    fn polling(&self) -> u16 {
        self.config().polling
    }
}

pub struct MockDevice {
    /// Last time we looked for a real receiver.
    last_probe: std::time::Instant,
    connected: bool,
    battery: u8,
    config: MouseConfig,
}

impl MockDevice {
    pub fn new() -> Self {
        Self {
            last_probe: std::time::Instant::now(),
            connected: true,
            battery: 87,
            config: MouseConfig::default(),
        }
    }

    pub fn set_connected(&mut self, connected: bool) {
        self.connected = connected;
    }

    fn ready(&self) -> Result<(), String> {
        if self.connected {
            Ok(())
        } else {
            Err("device is disconnected (simulated)".to_owned())
        }
    }
}

impl Default for MockDevice {
    fn default() -> Self {
        Self::new()
    }
}

impl HidBackend for MockDevice {
    fn name(&self) -> &str {
        "Simulated mouse"
    }
    fn firmware(&self) -> &str {
        "—"
    }
    fn serial(&self) -> &str {
        "—"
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
        self.ready()?;
        // Same checks as the real mouse, so the UI behaves identically.
        new.writes_from(&self.config)?;
        self.config = new.clone();
        Ok(())
    }
    fn download_macro(&mut self, _name: &str, steps: usize) -> Result<(), String> {
        self.ready()?;
        if steps == 0 {
            return Err("macro has no steps".to_owned());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Backend selection
// ---------------------------------------------------------------------------

/// The device the app talks to: the real mouse when one is found, otherwise
/// the in-process mock.
pub enum Device {
    Mock(MockDevice),
    Real(RealDevice),
}

impl Device {
    /// Prefer a connected IGNIX dongle; fall back to the mock.
    pub fn detect() -> (Self, Option<String>) {
        match RealDevice::open() {
            Ok(real) => (Device::Real(real), None),
            Err(err) => (Device::Mock(MockDevice::new()), Some(err)),
        }
    }

    /// True once real settings are known (always for the mock).
    pub fn loaded(&self) -> bool {
        self.real().is_none_or(|r| r.loaded())
    }

    pub fn is_real(&self) -> bool {
        matches!(self, Device::Real(_))
    }

    pub fn real(&self) -> Option<&RealDevice> {
        match self {
            Device::Real(real) => Some(real),
            Device::Mock(_) => None,
        }
    }

    pub fn backend_label(&self) -> &'static str {
        match self {
            Device::Real(r) if r.wireless() => "2.4 GHz receiver",
            Device::Real(_) => "USB cable",
            Device::Mock(_) => "Simulated (no mouse found)",
        }
    }

    /// Why the device is offline, when the backend knows.
    pub fn status_note(&self) -> Option<&str> {
        self.real().and_then(|r| r.last_error())
    }

    /// Only the mock can be "unplugged" from the UI.
    pub fn set_connected(&mut self, connected: bool) {
        if let Device::Mock(mock) = self {
            mock.set_connected(connected);
        }
    }

    /// Re-read the real mouse if it is due. Without one, look for a
    /// receiver that was plugged in after start and switch to it.
    /// Returns true when the device was polled or replaced.
    pub fn poll(&mut self, every: std::time::Duration) -> bool {
        match self {
            Device::Real(real) if real.due_for_refresh(every) => {
                real.refresh();
                true
            }
            Device::Mock(mock) if mock.last_probe.elapsed() >= every => {
                mock.last_probe = std::time::Instant::now();
                match RealDevice::open() {
                    Ok(real) => {
                        *self = Device::Real(real);
                        true
                    }
                    Err(_) => false,
                }
            }
            _ => false,
        }
    }

    fn inner(&self) -> &dyn HidBackend {
        match self {
            Device::Mock(d) => d,
            Device::Real(d) => d,
        }
    }

    fn inner_mut(&mut self) -> &mut dyn HidBackend {
        match self {
            Device::Mock(d) => d,
            Device::Real(d) => d,
        }
    }
}

impl HidBackend for Device {
    fn name(&self) -> &str {
        self.inner().name()
    }
    fn firmware(&self) -> &str {
        self.inner().firmware()
    }
    fn serial(&self) -> &str {
        self.inner().serial()
    }
    fn connected(&self) -> bool {
        self.inner().connected()
    }
    fn battery(&self) -> u8 {
        self.inner().battery()
    }
    fn config(&self) -> &MouseConfig {
        self.inner().config()
    }
    fn apply(&mut self, new: &MouseConfig) -> Result<(), String> {
        self.inner_mut().apply(new)
    }
    fn download_macro(&mut self, name: &str, steps: usize) -> Result<(), String> {
        self.inner_mut().download_macro(name, steps)
    }
}
