# Scorch

A small, fast settings app for the **IGNIX F7 Xtreme** wireless mouse, written in Rust with [egui](https://github.com/emilk/egui).

It talks to the mouse directly over USB HID. It changes DPI, polling rate, buttons and sensor settings without the vendor's software. The protocol was worked out by reverse engineering the official app, then checked against a real mouse.

![Scorch overview page](docs/overview.png)

> **Unofficial.** Scorch is an independent project. It isn't made, endorsed or supported by IGNIX or the mouse's manufacturer. It writes to your mouse's settings memory, so use it at your own risk.

## Features

- **Overview:** connection type (2.4 GHz receiver or USB cable), firmware, battery level and voltage, current DPI and polling rate.
- **DPI & Sensor:**
  - Up to 8 DPI stages, each with separate X/Y values and its own colour.
  - 50–30,000 DPI in 50-DPI steps, then up to 42,000 in 100-DPI steps.
  - Polling rate from 125 Hz to 8,000 Hz.
  - Lift-off distance, sensor mode (power saving or high performance), and the "highest performance" timer.
  - 20K FPS, motion sync, ripple control and angle snapping.
- **Buttons:** remap all five buttons (clicks, back/forward, DPI cycle/up/down, scrolling, polling-rate switch, disable). Set the key response time.
- **Power & Advanced:**
  - Sleep timer and sensor angle tuning (−30° to +30°).
  - Long-range mode for the receiver.
- **Macros:** a macro editor that imports and exports the vendor's `.ini` and binary macro files. Macros are stored on the PC; sending them to the mouse isn't supported yet.
- **Reconnects by itself:** when the mouse sleeps, is unplugged or switches between cable and receiver, Scorch picks it up again. Without a mouse it runs in a simulated mode.
- **Safe writes:** only changed settings are written. Each write is read back and compared, and the app shows what the mouse actually holds afterwards.
- **Light:** about 70 MB of RAM, OpenGL rendering, no background service.

## Install

Download the `.msi` from [Releases](../../releases) and run it. It installs to `Program Files\Scorch` with Start menu and desktop shortcuts, and upgrades older versions in place.

Requires Windows 10 or 11. On Windows 11 the window uses the Mica see-through background.

## Build from source

You need [Rust](https://rustup.rs) (edition 2024).

```powershell
cargo run --release
```

Run the tests:

```powershell
cargo test --release
```

Two extra tests talk to a real mouse and are skipped by default. `live_read_only` only reads. `live_round_trip` changes a few settings and restores them.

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

The mouse's receiver (USB `3554:F517`) and the wired mouse (`3554:F515`) expose a vendor HID interface on usage page `0xFF02`. Every request and reply is a 17-byte report:

| Byte | Meaning |
| --- | --- |
| 0 | Report ID `0x08` |
| 1 | Command: `0x03` online, `0x04` battery, `0x07` write flash, `0x08` read flash, `0x12` version, `0x16`/`0x17` set/get long range |
| 2–4 | Flash address (big-endian) |
| 5 | Length (at most 10 bytes per request) |
| 6–15 | Data |
| 16 | Checksum: `0x55 − sum(bytes 0..16)` |

Settings live in the first `0xC1` bytes of the mouse's flash. Each single-byte setting is stored as `value, 0x55 − value`. DPI slots, colours and button records are 4 bytes ending in `0x55 − sum(first three)`.

The full address map, the DPI encoding and the option values are documented in [`src/mouse.rs`](src/mouse.rs). The transport is in [`src/hid_real.rs`](src/hid_real.rs).

The protocol was recovered with [Ghidra](https://ghidra-sre.org) from the official app's `HIDUsb.dll` (`ProtocolDataUpdate`, `MouseConfigParser`) and its `FunctionSet::Set*` functions. Every value was then checked against reads and writes on a real mouse.

## Project layout

```
src/
  app.rs          window, sidebar, status bar, device polling
  theme.rs        colours, fonts and shared UI components
  hid.rs          device detection and the simulated mouse
  hid_real.rs     HID transport for the real mouse
  mouse.rs        flash layout and encoding of every setting
  macros/         macro model, .ini and binary formats, storage
  pages/          one file per screen
assets/           icon, mouse photo, Inter font (OFL)
installer/        WiX installer source and build script
```

## Credits

- UI font: [Inter](https://rsms.me/inter/) by Rasmus Andersson, under the SIL Open Font License (`assets/OFL-Inter.txt`).
- Built with [eframe/egui](https://github.com/emilk/egui) and [hidapi](https://github.com/ruabmbua/hidapi-rs).

## License

Scorch is released under the [MIT License](LICENSE). The bundled Inter font keeps its own SIL Open Font License.
