# Scorch

Unofficial Windows settings app for the **VortexSeries IGNIX Xtreme F7 Extreme** wireless mouse.

Scorch talks directly to the mouse over USB HID (2.4 GHz receiver or cable) to configure DPI, polling rate, buttons, sensor options, and power settings without the vendor software. Only changed settings are written to flash, and every write is read back to verify.

> Not affiliated with or endorsed by VortexSeries. Settings are written directly to the mouse's flash memory; use at your own risk.

## What it does

- **Overview:** battery level and voltage, firmware version, connection type, active DPI/polling rate, and current sensor/power state.
- **DPI & Sensor:** up to 8 DPI stages (independent X/Y and stage colour; 50–30,000 in 50-DPI steps, 30,100–42,000 in 100-DPI steps), 125–8,000 Hz polling rate, lift-off distance, LP/HP sensor mode, highest-performance timer, 20K FPS scanning, motion sync, ripple control, and angle snapping.
- **Buttons:** remap all 5 buttons and adjust debounce response time (0–15 ms).
- **Power & Advanced:** sleep timer, long-distance receiver mode, and sensor angle tuning (−30° to +30°).
- **Macros:** local macro editor with `.ini` and binary `Compx` import/export. Uploading macros to the mouse is not supported yet.

Without a mouse connected, Scorch runs in a simulated mode and switches automatically when the receiver or cable is plugged in.

## Install

Download the `.msi` installer from [Releases](../../releases) and run it (Windows 10/11). It installs to `Program Files\Scorch` and upgrades previous versions in place.

## Build

Requires [Rust](https://rustup.rs) (edition 2024):

```powershell
cargo run --release
cargo test --release
```

Hardware tests that talk to a real mouse are ignored by default:

```powershell
cargo test --release live_read_only -- --ignored --nocapture
```

To build the `.msi` installer with [WiX 5](https://wixtoolset.org) (`dotnet tool install --global wix --version 5.0.2`):

```powershell
powershell -ExecutionPolicy Bypass -File installer/build.ps1
```

## Protocol

Both the 2.4 GHz receiver (`3554:F517`) and wired mode (`3554:F515`) expose a vendor HID interface on usage page `0xFF02` using 17-byte reports:

| Byte | Meaning |
| --- | --- |
| 0 | Report ID `0x08` |
| 1 | Command (`0x03` online, `0x04` battery, `0x07` write flash, `0x08` read flash, `0x12` version, `0x16`/`0x17` long range) |
| 2–4 | Flash address (big-endian) |
| 5 | Length (max 10 bytes) |
| 6–15 | Payload |
| 16 | Checksum: `0x55 − sum(bytes 0..16)` |

Settings occupy `0x00..0xC1` in flash. Single-byte fields are stored as `[value, 0x55 − value]`; 4-byte records (DPI, colours, buttons) end in `0x55 − sum(first three)`. See [`src/mouse.rs`](src/mouse.rs) for the full address map and [`src/hid_real.rs`](src/hid_real.rs) for the transport.

## License

MIT ([`LICENSE`](LICENSE)). Bundles [Inter](https://rsms.me/inter/) under the SIL Open Font License ([`assets/OFL-Inter.txt`](assets/OFL-Inter.txt)).
