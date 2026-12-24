//! HID boundary and background device worker.
//!
//! All USB HID enumeration, polling, and flash writes run on a dedicated
//! background thread so the UI never blocks on HID timeouts or retries.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use eframe::egui;

use crate::hid_real::RealDevice;
use crate::mouse::MouseConfig;
use crate::win_hotplug::HotplugWatcher;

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
}

pub struct MockDevice {
    connected: bool,
    battery: u8,
    config: MouseConfig,
}

impl MockDevice {
    pub fn new() -> Self {
        Self {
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
}

// ---------------------------------------------------------------------------
// Snapshot read by the UI thread (zero blocking)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceSnapshot {
    pub name: String,
    pub firmware: String,
    pub serial: String,
    pub connected: bool,
    pub is_real: bool,
    pub wireless: bool,
    pub loaded: bool,
    pub battery: u8,
    pub battery_mv: u16,
    pub config: MouseConfig,
    pub last_error: Option<String>,
}

impl DeviceSnapshot {
    /// Placeholder shown briefly while the background thread opens the mouse.
    pub fn connecting() -> Self {
        Self {
            name: crate::hid_real::MOUSE_NAME.to_owned(),
            firmware: "—".to_owned(),
            serial: "—".to_owned(),
            connected: false,
            is_real: true,
            wireless: true,
            loaded: false,
            battery: 0,
            battery_mv: 0,
            config: MouseConfig::default(),
            last_error: Some("Connecting…".to_owned()),
        }
    }

    fn from_device(dev: &Device) -> Self {
        Self {
            name: dev.name().to_owned(),
            firmware: dev.firmware().to_owned(),
            serial: dev.serial().to_owned(),
            connected: dev.connected(),
            is_real: dev.is_real(),
            wireless: dev.real().is_some_and(|r| r.wireless()),
            loaded: dev.loaded(),
            battery: dev.battery(),
            battery_mv: dev.real().map_or(0, |r| r.battery_mv()),
            config: dev.config().clone(),
            last_error: dev.status_note().map(str::to_owned),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn firmware(&self) -> &str {
        &self.firmware
    }

    pub fn serial(&self) -> &str {
        &self.serial
    }

    pub fn connected(&self) -> bool {
        self.connected
    }

    pub fn is_real(&self) -> bool {
        self.is_real
    }

    pub fn loaded(&self) -> bool {
        self.loaded
    }

    pub fn battery(&self) -> u8 {
        self.battery
    }

    pub fn battery_mv(&self) -> u16 {
        self.battery_mv
    }

    pub fn config(&self) -> &MouseConfig {
        &self.config
    }

    pub fn dpi(&self) -> (u32, u32) {
        self.config.active_dpi()
    }

    pub fn dpi_levels(&self) -> Vec<u32> {
        self.config.levels()
    }

    pub fn dpi_index(&self) -> usize {
        self.config.active_stage
    }

    pub fn polling(&self) -> u16 {
        self.config.polling
    }

    pub fn backend_label(&self) -> &'static str {
        if self.is_real {
            if self.wireless {
                "2.4 GHz receiver"
            } else {
                "USB cable"
            }
        } else {
            "Simulated (no mouse found)"
        }
    }

    pub fn status_note(&self) -> Option<&str> {
        self.last_error.as_deref()
    }
}

// ---------------------------------------------------------------------------
// Background worker
// ---------------------------------------------------------------------------

enum WorkerCmd {
    Apply(MouseConfig),
    SetMockConnected(bool),
    Hotplug,
    Shutdown,
}

pub enum WorkerEvent {
    Initial {
        state: DeviceSnapshot,
    },
    Snapshot {
        state: DeviceSnapshot,
        switched_to_real: bool,
    },
    Applied {
        state: DeviceSnapshot,
        result: Result<(), String>,
    },
}

pub struct DeviceWorker {
    tx: Sender<WorkerCmd>,
    rx: Receiver<WorkerEvent>,
    stop: Arc<AtomicBool>,
    _hotplug: Option<HotplugWatcher>,
    handle: Option<JoinHandle<()>>,
}

impl DeviceWorker {
    pub fn spawn(ctx: egui::Context) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (evt_tx, evt_rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let hp_tx = cmd_tx.clone();
        let hotplug = HotplugWatcher::start(move || {
            let _ = hp_tx.send(WorkerCmd::Hotplug);
        });
        let has_hotplug = hotplug.is_some();
        let worker_stop = stop.clone();
        let handle = thread::Builder::new()
            .name("scorch-hid".to_owned())
            .spawn(move || worker_loop(ctx, cmd_rx, evt_tx, worker_stop, has_hotplug))
            .ok();
        Self {
            tx: cmd_tx,
            rx: evt_rx,
            stop,
            _hotplug: hotplug,
            handle,
        }
    }

    pub fn apply(&self, config: MouseConfig) {
        let _ = self.tx.send(WorkerCmd::Apply(config));
    }

    pub fn set_mock_connected(&self, connected: bool) {
        let _ = self.tx.send(WorkerCmd::SetMockConnected(connected));
    }

    pub fn try_recv(&self) -> Option<WorkerEvent> {
        self.rx.try_recv().ok()
    }
}

impl Drop for DeviceWorker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.tx.send(WorkerCmd::Shutdown);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn worker_loop(
    ctx: egui::Context,
    cmd_rx: Receiver<WorkerCmd>,
    evt_tx: Sender<WorkerEvent>,
    stop: Arc<AtomicBool>,
    has_hotplug: bool,
) {
    let mut device = match RealDevice::open_with_stop(stop.clone()) {
        Ok(real) => Device::Real(real),
        Err(_) => Device::Mock(MockDevice::new()),
    };

    let mut last_sent = DeviceSnapshot::from_device(&device);
    let _ = evt_tx.send(WorkerEvent::Initial {
        state: last_sent.clone(),
    });
    ctx.request_repaint();

    let mut pending: Option<WorkerCmd> = None;

    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        // Connected real mouse polls every 3 s for battery / DPI-button changes.
        // Sleeping mouse with dongle attached pings HID every 2 s to detect wake-up.
        // Unplugged receiver (`lost`) or simulated mode sleeps 30 s and wakes
        // immediately on WM_DEVICECHANGE without periodic SetupDi enumeration.
        let wait = if device.is_real() && device.connected() {
            Duration::from_secs(3)
        } else if device.is_real() && !device.lost() {
            Duration::from_secs(2)
        } else {
            Duration::from_secs(30)
        };

        let event = match pending.take() {
            Some(cmd) => Ok(cmd),
            None => cmd_rx.recv_timeout(wait),
        };

        match event {
            Ok(WorkerCmd::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(WorkerCmd::Apply(config)) => {
                let result = device.apply(&config);
                let snap = DeviceSnapshot::from_device(&device);
                last_sent = snap.clone();
                let _ = evt_tx.send(WorkerEvent::Applied {
                    state: snap,
                    result,
                });
                ctx.request_repaint();
            }
            Ok(WorkerCmd::SetMockConnected(connected)) => {
                device.set_connected(connected);
                let snap = DeviceSnapshot::from_device(&device);
                if snap != last_sent {
                    last_sent = snap.clone();
                    let _ = evt_tx.send(WorkerEvent::Snapshot {
                        state: snap,
                        switched_to_real: false,
                    });
                    ctx.request_repaint();
                }
            }
            Ok(WorkerCmd::Hotplug) => {
                // Coalesce bursts of WM_DEVICECHANGE notifications without
                // dropping Apply / Shutdown / SetMockConnected commands.
                let mut should_shutdown = false;
                loop {
                    match cmd_rx.try_recv() {
                        Ok(WorkerCmd::Hotplug) => continue,
                        Ok(WorkerCmd::Shutdown) | Err(TryRecvError::Disconnected) => {
                            should_shutdown = true;
                            break;
                        }
                        Ok(other) => {
                            pending = Some(other);
                            break;
                        }
                        Err(TryRecvError::Empty) => break,
                    }
                }
                if should_shutdown || stop.load(Ordering::Relaxed) {
                    break;
                }

                let was_real = device.is_real();
                match &mut device {
                    Device::Real(real) => real.refresh(true),
                    Device::Mock(_) => {
                        if let Ok(real) = RealDevice::open_with_stop(stop.clone()) {
                            device = Device::Real(real);
                        }
                    }
                }
                let snap = DeviceSnapshot::from_device(&device);
                let switched = !was_real && device.is_real();
                if snap != last_sent || switched {
                    last_sent = snap.clone();
                    let _ = evt_tx.send(WorkerEvent::Snapshot {
                        state: snap,
                        switched_to_real: switched,
                    });
                    ctx.request_repaint();
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                let was_real = device.is_real();
                match &mut device {
                    Device::Real(real) => real.refresh(!has_hotplug),
                    Device::Mock(_) => {
                        if let Ok(real) = RealDevice::open_with_stop(stop.clone()) {
                            device = Device::Real(real);
                        }
                    }
                }
                let snap = DeviceSnapshot::from_device(&device);
                let switched = !was_real && device.is_real();
                if snap != last_sent || switched {
                    last_sent = snap.clone();
                    let _ = evt_tx.send(WorkerEvent::Snapshot {
                        state: snap,
                        switched_to_real: switched,
                    });
                    ctx.request_repaint();
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Internal backend enum (owned by the worker thread)
// ---------------------------------------------------------------------------

enum Device {
    Mock(MockDevice),
    Real(RealDevice),
}

impl Device {
    fn loaded(&self) -> bool {
        self.real().is_none_or(|r| r.loaded())
    }

    fn is_real(&self) -> bool {
        matches!(self, Device::Real(_))
    }

    fn lost(&self) -> bool {
        self.real().is_some_and(|r| r.lost())
    }

    fn real(&self) -> Option<&RealDevice> {
        match self {
            Device::Real(real) => Some(real),
            Device::Mock(_) => None,
        }
    }

    fn status_note(&self) -> Option<&str> {
        self.real().and_then(|r| r.last_error())
    }

    fn set_connected(&mut self, connected: bool) {
        if let Device::Mock(mock) = self {
            mock.set_connected(connected);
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
}
