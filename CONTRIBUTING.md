# Contributing to Scorch

Bug reports, fixes and documentation improvements are welcome.

## Reporting a problem

[Open an issue](../../issues/new/choose). Include the Scorch version, Windows version and how the mouse was connected.

## Setting up

You need Windows 10 or 11 and [Rust](https://rustup.rs).

```powershell
cargo clippy --all-targets -- -D warnings
cargo test --release
```

## Sending a change

1. Fork the repository and create a branch from `main`.
2. Keep each pull request to one change. For anything large, open an issue first.
3. Run the commands above. GitHub Actions also checks every pull request.
4. Describe what you changed and how you tested it.

## Project notes

- Hardware tests are skipped by default. `live_read_only` only reads from the mouse. `live_round_trip` writes to it, then restores the original settings.
- Changes to flash writes need extra care. Keep the read-back check and say whether you tested on a real mouse.
- The [README](README.md#usb-hid-protocol--flash-layout) documents the protocol and flash layout.
