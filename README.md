# Scorch

Unofficial, 100% pure-Rust Windows settings app for the **VortexSeries IGNIX Xtreme F7 Extreme** wireless mouse.

Scorch communicates directly with the mouse over USB HID (2.4 GHz receiver or USB cable) using native Win32 HID APIs (`hid.dll`, `setupapi.dll`, `kernel32.dll`) with no C dependencies, no background service, and no telemetry. Only changed settings are written to the mouse's flash memory, and every write is read back and compared before updating the UI.

![Scorch overview](docs/overview.png?v=1.1.1)

> **Unofficial.** Scorch is an independent project. It is not made, endorsed, or supported by VortexSeries. Settings are written directly to the mouse's flash memory; use at your own risk.

---

## Features

### Overview
- Displays live connection state (`2.4 GHz receiver`, `USB cable`, `Offline`, or `Simulated`), firmware version, battery percentage (interpolated from the vendor voltage curve), and raw battery voltage in volts.
- Shows active DPI, active stage index, polling rate, and report interval in milliseconds.
- Interactive **DPI Stages** bar chart: click any stage bar to jump straight to editing that stage.
- **Configuration** summary showing current sensor mode, lift-off distance, motion sync, 20K FPS scanning, sleep timer, and long-distance receiver mode.
- **Profiles:** save your current mouse configuration as named presets (e.g., *Desktop*, *FPS*) in `%LOCALAPPDATA%\Scorch\profiles\` and switch between them in one click using diffed flash writes.

### DPI & Sensor
- **DPI Stages (1–8):** configure how many stages the mouse cycles through (`1` to `8`), pick the active stage, and assign a custom RGB stage color to each slot.
- **Independent or Linked X/Y DPI:** edit X and Y together (`Same X and Y`) or independently. Supports the full PAW3950 range:
  - `50`–`30,000` DPI in `50`-DPI steps
  - `30,100`–`42,000` DPI in `100`-DPI steps
  - Quick presets (`400`, `800`, `1600`, `2400`, `3200`, `6400`, `12800`), logarithmic slider, and exact numeric entry.
- **Polling Rate:** `125`, `250`, `500`, `1000`, `2000`, `4000`, and `8000` Hz (with report interval readout).
- **Sensor Mode:** `LP · power saving` or `HP · high performance` (wired mode uses Corded mode automatically).
- **Lift-Off Distance (LOD):** `0.7 mm`, `1 mm`, or `2 mm`.
- **Highest Performance Timer:** toggle on/off and set duration (`10 s`, `30 s`, `1 min`, `2 min`, `3 min`, `5 min`, `10 min`, `15 min`, `35 min`, `40 min`).
- **Sensor Toggles:**
  - **20K FPS scanning** (20,000 FPS sensor frame rate)
  - **Motion sync** (aligns sensor reads with USB polls)
  - **Ripple control** (high-DPI jitter smoothing)
  - **Angle snapping** (straightens near-horizontal/vertical movement)

### Buttons
- Numbered top-down diagram of the mouse mapped to all 5 physical buttons (Left, Right, Wheel, Side rear, Side front).
- Per-button remapping with one-click reset to default. Supported functions:
  - `Left click`, `Right click`, `Wheel click`, `Back`, `Forward`
  - `DPI cycle`, `DPI +`, `DPI −`
  - `Scroll up`, `Scroll down`, `Scroll left`, `Scroll right`
  - `Polling rate switch`, `Disabled`
- **Safety guard:** refuses to apply a configuration unless at least one button remains assigned to `Left click`.
- **Key Response Time (Debounce):** `0`–`15 ms` in `1 ms` steps, with a double-click warning below `3 ms`.

### Power & Advanced
- **Mouse Sleep Time:** `10 s`, `30 s`, `1 min`, `2 min`, `3 min`, `5 min`, `10 min`, or `15 min` of inactivity before sleep.
- **Long Distance Mode:** toggles stronger receiver radio link (stored on the receiver, not in mouse flash).
- **Sensor Angle Tuning:** `−30°` to `+30°` in `1°` steps with a live rotated mouse outline preview and one-click reset to `0°`.

### Macros
- Three-column editor: local macro library, step sequence table (virtualized scrolling for large macros), and step/macro inspector.
- Step operations: add delay, add key press, duplicate, reorder up/down, delete, rename, and delete macro (with optional confirmation dialog).
- Supports all 4 playback modes: `Default` (`0xFF`), `Toggle` (`0xFE`), `Hold` (`0xFD`), and `Repeat` (`1`–`250` times).
- Full USB HID key picker grouped by Control, Letters, Digits, Function, Navigation, Numpad, and Symbols, with per-step hold time (`1`–`600,000 ms`) and key-up marker flag.
- **Import / Export:**
  - Vendor line-oriented `.ini` format (import single, export single, or export entire library to a folder).
  - Vendor binary `Compx` container format (import/export, including automatic repair of the vendor app's legacy UTF-16 marker bug).
  - Import files are bounded to 4 MB and 10,000 steps; key tokens and filenames are sanitized to prevent injection or Windows reserved-name collisions.
- *Note:* macros are stored locally on the PC; uploading macros to the mouse's flash is not supported yet.

### Connectivity, Safety & Desktop Integration
- **Background HID worker & USB hotplug:** all USB HID enumeration, polling, reconnection, and flash writes run on a dedicated thread so the UI never freezes on sleep/wake timeouts. A Win32 `WM_DEVICECHANGE` watcher detects USB HID plug/unplug events instantly without periodic device enumeration when disconnected.
- **System tray & low-battery alerts:** optional native Windows system tray icon (`Shell_NotifyIconW`, automatically restored after Explorer restarts) showing live battery % on hover and sending a Windows warning notification when wireless battery drops to 15% or below.
- **Automatic reconnection:** recovers automatically when the mouse sleeps, wakes, is unplugged, or switches between USB cable and 2.4 GHz receiver (including switching to USB cable while the 2.4 GHz receiver remains plugged in).
- **Simulated mode:** when no hardware is connected, Scorch runs against an in-process simulated mouse (can be toggled offline/online in Settings) and switches automatically once a real receiver or cable is plugged in.
- **Diffed & verified flash writes:** validates every field (including DPI record check bytes) before sending, writes only changed addresses, checks the device echo, reads every written byte back from flash to confirm, and keeps unsaved edits intact if a write fails.
- **Keyboard shortcuts:** `Ctrl+S` saves the active macro on the Macros page, or applies pending changes on device settings pages.
- **Windows 11 Mica backdrop:** applies native DWM Mica transparency on Windows 11 22H2+ via `dwmapi.dll`, falling back cleanly to a solid dark surface on Windows 10.
- **Atomic local storage:** saves macros, `catalog.json`, and `settings.json` in `%LOCALAPPDATA%\Scorch` using write-then-rename atomic replacement, and migrates older `%LOCALAPPDATA%\IGNIX Xtreme Replica` folders automatically.

---

## Install

Download either the `.msi` installer (installs to `Program Files\Scorch` with shortcuts and in-place upgrades) or the standalone portable `scorch.exe` from [Releases](../../releases). Requires Windows 10 or 11 (x64).

---

## Build from Source

Requires [Rust](https://rustup.rs) (edition 2024). No C compiler is required for dependencies—Scorch links only against standard Windows system libraries (`hid.dll`, `setupapi.dll`, `dwmapi.dll`, `opengl32.dll`).

```powershell
# Run in release mode
cargo run --release

# Run unit tests
cargo test --release
```

Two additional hardware tests talk to a physical mouse and are skipped by default (`live_read_only` only reads; `live_round_trip` modifies a few settings, verifies them, and restores the originals):

```powershell
cargo test --release live_read_only -- --ignored --nocapture
```

### Build the MSI Installer

Requires [WiX Toolset 5](https://wixtoolset.org) and the WiX Util extension (`dotnet tool install --global wix --version 5.0.2` and `wix extension add -g WixToolset.Util.wixext/5.0.2`):

```powershell
powershell -ExecutionPolicy Bypass -File installer/build.ps1
```

Outputs `dist\Scorch-<version>.msi`.

---

## USB HID Protocol & Flash Layout

Both the 2.4 GHz receiver (`VID 0x3554`, `PID 0xF517`) and wired mouse (`VID 0x3554`, `PID 0xF515`) expose a vendor HID collection on usage page `0xFF02` using 17-byte reports:

| Byte | Meaning |
| --- | --- |
| `0` | Report ID (`0x08`) |
| `1` | Command: `0x03` online, `0x04` battery, `0x07` write flash, `0x08` read flash, `0x12` firmware version, `0x16` set long range, `0x17` get long range |
| `2..=4` | Flash address (24-bit big-endian) |
| `5` | Payload length (max 10 bytes per flash request) |
| `6..=15` | Payload data |
| `16` | Checksum: `0x55 − sum(bytes[0..16])` (wrapping) |

### Flash Memory Map (`0x00..0xC1`)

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

See [`src/mouse.rs`](src/mouse.rs) for the full encoding/decoding logic, [`src/hid_real.rs`](src/hid_real.rs) for the command protocol, and [`src/win_hid.rs`](src/win_hid.rs) for the Win32 HID transport.

---

## Project Layout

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

## Contributing

Bug reports and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for setup and checks.

## License

Scorch is licensed under the [MIT License](LICENSE). The bundled [Inter](https://rsms.me/inter/) font is licensed under the SIL Open Font License 1.1 ([`assets/OFL-Inter.txt`](assets/OFL-Inter.txt)).
