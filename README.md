<p align="center">
  <img src="docs/images/scorch-logo.png" width="112" height="112" alt="Scorch — Pure-Rust settings app for the VortexSeries IGNIX F7 Extreme" />
</p>

<h1 align="center">Scorch — Native Rust Settings App for the IGNIX F7 Extreme</h1>

<p align="center">
  <strong>Unofficial, 100% pure-Rust Windows configurator for the VortexSeries IGNIX Xtreme F7 Extreme wireless mouse.</strong><br/>
  Direct Win32 USB HID over 2.4 GHz or cable, PAW3950 DPI &amp; 8000 Hz tuning, ±30° angle calibration, macros, and read-back verified flash writes.
</p>

<p align="center">
  <a href="https://github.com/swiftxzs/scorch/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/swiftxzs/scorch?color=d9532f" /></a>
  <a href="https://github.com/swiftxzs/scorch/releases"><img alt="Total downloads" src="https://img.shields.io/github/downloads/swiftxzs/scorch/total?color=0f766e" /></a>
  <a href="https://github.com/swiftxzs/scorch/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/swiftxzs/scorch/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="#get-started"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-1674ca" /></a>
  <a href="#usb-hid-protocol--flash-layout"><img alt="Pure Rust Win32 HID" src="https://img.shields.io/badge/Rust-Win32%20HID-087e82" /></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-365469" /></a>
</p>

<p align="center">
  <a href="https://github.com/swiftxzs/scorch/releases/latest"><strong>Download for Windows</strong></a> &nbsp;·&nbsp;
  <a href="#what-you-can-do">Features</a> &nbsp;·&nbsp;
  <a href="#showcase">Showcase</a> &nbsp;·&nbsp;
  <a href="#get-started">Get started</a> &nbsp;·&nbsp;
  <a href="#usb-hid-protocol--flash-layout">HID Protocol</a> &nbsp;·&nbsp;
  <a href="#documentation">Docs</a>
</p>

<p align="center">
  <img src="docs/images/scorch-demo.gif" alt="Live animated walkthrough of Scorch — Overview, PAW3950 DPI & Sensor stages, 5-button hardware map, ±30° sensor angle tuning, 3-column Macro Editor, and Settings" />
</p>

**Scorch** communicates directly with the **VortexSeries IGNIX Xtreme F7 Extreme** over USB HID (`2.4 GHz` receiver or USB cable) using native Win32 APIs (`hid.dll`, `setupapi.dll`, `kernel32.dll`) with **zero C dependencies, no background service, and no telemetry**. Only changed settings are written to flash, and every write is read back and compared before updating the UI.

> [!IMPORTANT]
> **Unofficial project:** Scorch is independent and not made, endorsed, or supported by VortexSeries. Settings are written directly to the mouse's flash memory; use at your own risk.

## What you can do

### Feature overview

| Area | Key Capabilities | Highlights |
| --- | --- | --- |
| **Overview & Profiles** | Live connection state (`2.4 GHz receiver`, `USB cable`, `Offline`, `Simulated`), firmware version, voltage-curve battery %, raw voltage, interactive DPI stage bar chart, and one-click named presets (`Desktop`, `FPS`) in `%LOCALAPPDATA%\Scorch\profiles\`. | `Live telemetry` · `Diffed presets` |
| **DPI & PAW3950 Sensor** | `1–8` stages with per-stage RGB color, linked or independent X/Y DPI (`50–30,000` in 50-steps, `30,100–42,000` in 100-steps), `125–8000 Hz` polling, `LP`/`HP`/Corded modes, `0.7 / 1 / 2 mm` LOD, Highest Performance timer, 20K FPS scan, Motion Sync, Ripple Control, and Angle Snapping. | `42,000 DPI` · `8000 Hz` · `20K FPS` |
| **Buttons & Debounce** | Numbered top-down mouse diagram for all 5 physical buttons (clicks, navigation, DPI/scroll/polling/disabled), safety guard preventing removal of the last `Left click`, and `0–15 ms` debounce with double-click warning below `3 ms`. | `5-button map` · `Left-click guard` |
| **Power & Angle Tuning** | Sleep timer (`10 s`–`15 min`), receiver **Long Distance Mode**, and **`−30°` to `+30°`** sensor angle calibration (`1°` steps) with a live rotated mouse outline preview. | `±30° angle` · `Long Distance` |
| **Macro Editor** | 3-column virtualized editor with `Default` / `Toggle` / `Hold` / `Repeat` (`1–250×`) modes, full grouped USB HID key picker, and vendor `.ini` + binary `Compx` import/export (including legacy UTF-16 repair and strict size/token validation). | `.ini` + `Compx` · `10K-step cap` |
| **Desktop & Reliability** | Dedicated HID worker thread, instant Win32 `WM_DEVICECHANGE` USB hotplug, Windows 11 Mica backdrop, optional system tray icon with ≤15% low-battery alerts, automatic sleep/cable/receiver reconnect, and built-in **Simulated mode** when unplugged. | `Hotplug` · `Tray alerts` · `Mica` |

### Why people use Scorch

- **Diffed & read-back verified flash writes:** Validates every field (including DPI check bytes), writes only modified flash addresses, checks the device echo, and reads every written byte back before confirming — keeping unsaved edits intact if a write fails.
- **Zero-freeze USB hotplug:** All HID enumeration, polling, and writes run on a background worker thread driven by `WM_DEVICECHANGE`, recovering seamlessly when switching between USB cable and the 2.4 GHz receiver.
- **No bloat, no background daemon:** Links only against standard Windows system DLLs (`hid.dll`, `setupapi.dll`, `dwmapi.dll`, `opengl32.dll`), with `Ctrl+S` quick-apply and atomic write-then-rename storage in `%LOCALAPPDATA%\Scorch`.
- **Safe offline experimentation:** Runs against an in-process simulated mouse when hardware is disconnected and automatically switches to the real device the moment it connects.

## Showcase

![Scorch overview](docs/overview.png?v=1.1.1)

> [!TIP]
> **Macros note:** Macros are currently stored locally on your PC (`%LOCALAPPDATA%\Scorch`) with full `.ini` and `Compx` import/export; uploading macros into mouse flash is not supported yet.

## Get started

### 1. Install on Windows

Download either the **`.msi` installer** (`Program Files\Scorch` with Start Menu shortcuts and in-place upgrades) or the standalone portable **`scorch.exe`** from the [latest release](https://github.com/swiftxzs/scorch/releases/latest). Requires Windows 10 or 11 (x64).

### 2. Build from source

Requires [Rust](https://rustup.rs) (edition 2024). No C compiler is needed for dependencies.

```powershell
# Run in release mode
cargo run --release

# Run unit tests
cargo test --release
```

Hardware tests against a physical mouse are `#[ignore]`d by default (`live_read_only` only reads; `live_round_trip` tests writes and restores originals):

```powershell
cargo test --release live_read_only -- --ignored --nocapture
```

Build the `.msi` installer (`dist\Scorch-<version>.msi`) with WiX Toolset 5 (`dotnet tool install --global wix --version 5.0.2` and `wix extension add -g WixToolset.Util.wixext/5.0.2`):

```powershell
powershell -ExecutionPolicy Bypass -File installer/build.ps1
```

## USB HID protocol & flash layout

Both the 2.4 GHz receiver (`VID 0x3554`, `PID 0xF517`) and wired mouse (`VID 0x3554`, `PID 0xF515`) expose a vendor HID collection on usage page `0xFF02` using 17-byte reports:

| Byte | Meaning |
| --- | --- |
| `0` | Report ID (`0x08`) |
| `1` | Command: `0x03` online, `0x04` battery, `0x07` write flash, `0x08` read flash, `0x12` firmware version, `0x16` set long range, `0x17` get long range |
| `2..=4` | Flash address (24-bit big-endian) |
| `5` | Payload length (max 10 bytes per flash request) |
| `6..=15` | Payload data |
| `16` | Checksum: `0x55 − sum(bytes[0..16])` (wrapping) |

<details>
<summary><strong>Flash memory map (<code>0x00..0xC1</code>)</strong></summary>

Single-byte settings are stored as `[value, 0x55 − value]`. 4-byte records (DPI slots, stage colors, button functions) end with `0x55 − sum(first three bytes)`.

| Address | Size | Setting |
| --- | --- | --- |
| `0x00` | 2 B | Report rate (`0x08`=125, `0x04`=250, `0x02`=500, `0x01`=1000, `0x10`=2000, `0x20`=4000, `0x40`=8000 Hz) |
| `0x02` | 2 B | Active DPI stage count (`1..=8`) |
| `0x04` | 2 B | Current active DPI stage (`0..stage_count`) |
| `0x08` | 2 B | 20K FPS scanning (`0`/`1`) |
| `0x0A` | 2 B | Lift-off distance (`3`=0.7 mm, `1`=1 mm, `2`=2 mm) |
| `0x0C` | 32 B | 8 × 4-byte DPI slots (`[x_lo, y_lo, ex, chk]`, PAW3950 step encoding) |
| `0x2C` | 32 B | 8 × 4-byte stage RGB colors (`[r, g, b, chk]`) |
| `0x60` | 20 B | 5 × 4-byte button assignments (`[kind, hi, lo, chk]`) |
| `0xA9` | 2 B | Key response debounce (`0..=15` ms) |
| `0xAB` | 2 B | Motion sync (`0`/`1`) |
| `0xAD` | 2 B | Sleep timer (10-second units) |
| `0xAF` | 2 B | Angle snapping (`0`/`1`) |
| `0xB1` | 2 B | Ripple control (`0`/`1`) |
| `0xB5` | 2 B | Highest performance mode (`0`/`1`) |
| `0xB7` | 2 B | Highest performance duration (10-second units) |
| `0xB9` | 2 B | Sensor mode (`0`=LP, `1`=HP, `2`=Corded when wired) |
| `0xBD` | 2 B | Sensor angle (`i8`, `−30..=30`) |
| `0xBF` | 2 B | Sensor angle enabled flag (`0`/`1`) |

See [`src/mouse.rs`](src/mouse.rs), [`src/hid_real.rs`](src/hid_real.rs), and [`src/win_hid.rs`](src/win_hid.rs) for full encoding and transport details.

</details>

<details>
<summary><strong>Project layout</strong></summary>

```text
src/
  main.rs         entry point
  app.rs          window, sidebar, toasts, confirmation dialogs, worker event pump
  backdrop.rs     Windows 11 Mica backdrop via dwmapi.dll
  win_hid.rs      pure-Rust Win32 HID transport (hid.dll, setupapi.dll, kernel32.dll)
  win_hotplug.rs  pure-Rust Win32 WM_DEVICECHANGE USB hotplug listener
  tray.rs         pure-Rust Win32 system tray icon and low-battery alerts
  profiles.rs     named mouse configuration profile store
  hid.rs          background HID worker thread, device snapshots, simulated mouse
  hid_real.rs     VortexSeries IGNIX command/flash protocol
  mouse.rs        flash layout, validation, DPI & report-rate encoding
  keys.rs         USB HID key name table for macros
  theme.rs        dark ember palette, 6-step type scale, shared UI controls
  macros/         macro model, .ini and binary Compx codecs, atomic local store
  pages/          overview, dpi/sensor, buttons, power/advanced, macros, settings, about
assets/           window icon, mouse photo, Inter font (OFL)
installer/        WiX installer definition and build script
```

</details>

## Documentation

| I want to… | Open |
| --- | --- |
| Download the latest Windows `.msi` or portable `.exe` | [GitHub Releases](https://github.com/swiftxzs/scorch/releases/latest) |
| Read the product brief &amp; design system tokens | [PRODUCT.md](PRODUCT.md) · [DESIGN.md](DESIGN.md) |
| Inspect the HID packet codec & flash map | [`src/mouse.rs`](src/mouse.rs) · [`src/hid_real.rs`](src/hid_real.rs) |
| Report a bug or contribute | [Issues](https://github.com/swiftxzs/scorch/issues/new/choose) · [CONTRIBUTING.md](CONTRIBUTING.md) |
| View CI builds & tests | [GitHub Actions](https://github.com/swiftxzs/scorch/actions) |

## License and credits

[MIT License](LICENSE). The bundled [Inter](https://rsms.me/inter/) font is licensed under the SIL Open Font License 1.1 ([`assets/OFL-Inter.txt`](assets/OFL-Inter.txt)).

Unofficial community project — not affiliated with, endorsed by, or supported by VortexSeries.
