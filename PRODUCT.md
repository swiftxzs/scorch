# Scorch — Product Context

## Purpose
Scorch is an unofficial, pure-Rust Windows configurator for the **VortexSeries IGNIX Xtreme F7 Extreme** wireless mouse. It communicates directly over Win32 USB HID (`2.4 GHz` receiver or USB cable) with zero C dependencies, no background daemon, and no telemetry.

## Surface Mode
**Operate** — users open Scorch to inspect battery/DPI telemetry, tune PAW3950 sensor stages, remap the 5 physical buttons, adjust ±30° sensor angle or sleep timers, and edit macros safely. Every flash write is diffed and read-back verified.

## Platform
`windows-native` (Rust `eframe` / `egui` + Win32 HID + Windows 11 Mica backdrop + optional system tray).

## Users
1. **Competitive FPS Player** — tweaks DPI stages, 1000–8000 Hz polling, 0.7 mm LOD, Motion Sync, 20K FPS scan, and ±30° sensor angle calibration, and switches named presets (`Desktop`, `FPS`).
2. **Everyday Power User** — monitors wireless battery level, configures sleep timers and button bindings safely (with a guard preventing removal of the last Left Click), and manages `.ini` / `Compx` macros.

## Primary Actions
- **Overview**: Check connection/battery/DPI/polling telemetry, click a DPI stage bar to edit, or apply/save a named profile.
- **DPI & Sensor**: Configure 1–8 DPI stages (linked or X/Y, per-stage RGB), polling rate, LOD, and PAW3950 sensor toggles.
- **Buttons**: Remap all 5 mouse buttons on an interactive top-down diagram and tune 0–15 ms debounce.
- **Power & Advanced**: Set sleep timer, receiver Long Distance Mode, and ±30° sensor angle with live rotated preview.
- **Macros**: Record/edit local macros and import/export `.ini` or binary `Compx` files.
