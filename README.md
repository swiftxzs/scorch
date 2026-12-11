# Scorch

A small, fast settings app for the **VortexSeries IGNIX Xtreme F7 Extreme** wireless mouse (by **VortexSeries**), written in Rust with [egui](https://github.com/emilk/egui).

Scorch talks to the mouse directly over USB HID—changing DPI, polling rate, buttons, sensor, and power settings without the vendor's software. The protocol was worked out by reverse engineering the official app and verified against a real mouse.

> **Unofficial.** Scorch is an independent project. It isn't made, endorsed, or supported by VortexSeries. It writes to your mouse's flash memory, so use it at your own risk.

## Features

- **Overview:** connection state (2.4 GHz receiver or USB cable), firmware version, battery level and voltage, active DPI and polling rate, interactive DPI stage strip, and a live configuration summary.
- **DPI & Sensor:**
  - Up to 8 DPI stages, each with independent X/Y values and stage colour.
  - 50–30,000 DPI in 50-DPI steps, and 30,100–42,000 in 100-DPI steps.
  - Polling rate from 125 Hz to 8,000 Hz.
  - Lift-off distance, sensor mode (LP / HP), and highest-performance timer.
  - 20K FPS scanning, motion sync, ripple control, and angle snapping.
- **Buttons:** remap all five buttons (clicks, back/forward, DPI cycle/up/down, scrolling, polling-rate switch, disable) and set the debounce response time (0–15 ms).
- **Power & Advanced:** sleep timer, long-distance receiver mode, and sensor angle tuning (−30° to +30°).
- **Macros:** local macro editor with virtualised step list and `.ini` / binary `Compx` import and export. Uploading macros to the mouse isn't supported yet.
- **Non-blocking HID worker:** all USB HID polling and flash writes run on a dedicated background thread so the UI stays responsive even when the mouse sleeps, wakes, or switches between cable and receiver. Without a mouse, Scorch runs in a simulated mode.
- **Safe writes:** only changed settings are written to flash. Every write is read back and verified, and local macro/settings files are written atomically.
- **Lightweight:** OpenGL rendering, no bundled fallback font bloat, zero telemetry, and no background service.

## Install

Download `Scorch-1.0.1.msi` from [Releases](../../releases) and run it. It installs to `Program Files\Scorch` with Start menu and desktop shortcuts, and upgrades older versions in place.

Requires Windows 10 or 11. On Windows 11, the window uses the native Mica backdrop.

## Build from source

Requires [Rust](https://rustup.rs) (edition 2024).

```powershell
cargo run --release
```

Run the unit tests:

```powershell
cargo test --release
```

Two additional tests talk to a real mouse and are skipped by default (`live_read_only` only reads; `live_round_trip` changes a few settings and restores them):

```powershell
cargo test --release live_read_only -- --ignored --nocapture
```

### Build the installer

The installer is built with [WiX Toolset 5](https://wixtoolset.org) (`dotnet tool install --global wix --version 5.0.2`):

```powershell
powershell -ExecutionPolicy Bypass -File installer/build.ps1
```

The `.msi` is written to `dist/`.

## How it works

The mouse's receiver (USB `3554:F517`) and wired mode (`3554:F515`) expose a vendor HID interface on usage page `0xFF02`. Every request and reply is a 17-byte report:

| Byte | Meaning |
| --- | --- |
| 0 | Report ID `0x08` |
| 1 | Command: `0x03` online, `0x04` battery, `0x07` write flash, `0x08` read flash, `0x12` version, `0x16`/`0x17` set/get long range |
| 2–4 | Flash address (big-endian) |
| 5 | Length (at most 10 bytes per request) |
| 6–15 | Data |
| 16 | Checksum: `0x55 − sum(bytes 0..16)` |

Settings live in the first `0xC1` bytes of flash. Single-byte settings are stored as `value, 0x55 − value`; DPI slots, colours, and button records are 4 bytes ending in `0x55 − sum(first three)`.

The full address map, DPI encoding, and option values are documented in [`src/mouse.rs`](src/mouse.rs). The HID transport is in [`src/hid_real.rs`](src/hid_real.rs) and the background worker in [`src/hid.rs`](src/hid.rs).

## Project layout

```text
src/
  app.rs          window, sidebar, toasts, worker event pump
  backdrop.rs     Windows 11 Mica backdrop via dwmapi
  hid.rs          background HID worker, snapshots, simulated mouse
  hid_real.rs     USB HID transport for the real mouse
  mouse.rs        flash layout, validation, and encoding of every setting
  theme.rs        palette, 6-step type scale, and shared UI controls
  macros/         macro model, .ini and Compx codecs, atomic local store
  pages/          one file per screen
assets/           icon, mouse photo, Inter font (OFL)
installer/        WiX installer source and build script
```

## Credits

- UI font: [Inter](https://rsms.me/inter/) by Rasmus Andersson, under the SIL Open Font License (`assets/OFL-Inter.txt`).
- Built with [eframe/egui](https://github.com/emilk/egui) and [hidapi](https://github.com/ruabmbua/hidapi-rs).

## License

Scorch is released under the [MIT License](LICENSE). The bundled Inter font keeps its own SIL Open Font License.
