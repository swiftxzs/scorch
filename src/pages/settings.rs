use eframe::egui::{self, Align, Layout, RichText};

use crate::app::{IgnixApp, ToastKind};
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(ui, "Settings", |_| {});

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.columns(2, |columns| {
                columns[0].set_width((width - 12.0) / 2.0);
                columns[1].set_width((width - 12.0) / 2.0);
                storage(app, &mut columns[0]);
                columns[0].add_space(12.0);
                defaults(app, &mut columns[0]);
                if !app.store.warnings.is_empty() || !app.profiles.warnings.is_empty() {
                    columns[0].add_space(12.0);
                    warnings(app, &mut columns[0]);
                }

                device_card(app, &mut columns[1]);
                columns[1].add_space(12.0);
                danger(app, &mut columns[1]);
            });
            ui.add_space(18.0);
        });
}

fn storage(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Macro library");
        ui.add_space(6.0);
        let path = app.store.dir.display().to_string();
        ui.label(
            RichText::new(&path)
                .size(theme::T_XS)
                .color(theme::MID)
                .family(egui::FontFamily::Monospace),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if ui.add(theme::ghost_small("Copy path")).clicked() {
                ui.ctx().copy_text(path);
                app.notify(ToastKind::Info, "Data folder path copied");
            }
            if ui.add(theme::ghost_small("Reload")).clicked() {
                app.save_dirty();
                app.store.reload();
                app.profiles.reload();
                if app.store.macros.is_empty() {
                    app.editor.selected_macro = 0;
                    app.editor.selected_step = None;
                    app.editor.rename_buf.clear();
                } else {
                    app.editor.selected_macro =
                        app.editor.selected_macro.min(app.store.macros.len() - 1);
                    let mac = &app.store.macros[app.editor.selected_macro];
                    app.editor.selected_step = (!mac.steps.is_empty()).then_some(0);
                    app.editor.rename_buf = mac.name.clone();
                }
                app.editor.dirty = false;
                let total_warnings = app.store.warnings.len() + app.profiles.warnings.len();
                if total_warnings == 0 {
                    app.notify(
                        ToastKind::Ok,
                        format!(
                            "Reloaded {} macros and {} profiles",
                            app.store.macros.len(),
                            app.profiles.profiles.len()
                        ),
                    );
                } else {
                    app.notify(
                        ToastKind::Err,
                        format!(
                            "Reloaded with {total_warnings} warning(s) — see Load warnings below."
                        ),
                    );
                }
            }
            if ui.add(theme::ghost_small("Export all")).clicked() {
                app.export_all();
            }
        });
    });
}

fn defaults(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Editor defaults");
        ui.add_space(8.0);
        let mut save = false;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("New delay")
                    .size(theme::T_SM)
                    .color(theme::MUTED),
            );
            let resp = ui.add(
                egui::DragValue::new(&mut app.settings.default_delay_ms)
                    .range(1..=600_000)
                    .speed(5.0)
                    .suffix(" ms"),
            );
            if resp.drag_stopped() || resp.lost_focus() {
                save = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("New key hold")
                    .size(theme::T_SM)
                    .color(theme::MUTED),
            );
            let resp = ui.add(
                egui::DragValue::new(&mut app.settings.default_hold_ms)
                    .range(1..=600_000)
                    .speed(5.0)
                    .suffix(" ms"),
            );
            if resp.drag_stopped() || resp.lost_focus() {
                save = true;
            }
        });
        if ui
            .checkbox(
                &mut app.settings.confirm_delete,
                "Confirm before deleting a macro",
            )
            .changed()
        {
            save = true;
        }
        if ui
            .checkbox(
                &mut app.settings.tray_icon,
                "System tray icon & wireless low-battery alerts (≤ 15%)",
            )
            .changed()
        {
            app.sync_tray_enabled();
            save = true;
        }
        if save {
            app.save_settings();
        }
    });
}

fn device_card(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let real = app.device.is_real();
        theme::section(ui, if real { "Device" } else { "Simulated device" });
        ui.add_space(8.0);
        let mut connected = app.device.connected();
        if !real
            && ui
                .checkbox(&mut connected, "Connected (simulated)")
                .changed()
        {
            app.worker.set_mock_connected(connected);
            if connected {
                app.notify(ToastKind::Ok, "Simulated device connected");
            } else {
                app.notify(ToastKind::Info, "Simulated device disconnected");
            }
        }
        ui.spacing_mut().item_spacing.y = 6.0;
        theme::key_value(ui, "Manufacturer", crate::hid_real::MANUFACTURER);
        theme::key_value(ui, "Model", app.device.name());
        theme::key_value(ui, "Firmware", app.device.firmware());
        theme::key_value(ui, "Serial", app.device.serial());
        let battery_text = if app.device.connected() {
            format!("{}%", app.device.battery().min(100))
        } else {
            "—".to_owned()
        };
        theme::key_value(ui, "Battery", &battery_text);
        theme::key_value(ui, "Connection", app.device.backend_label());
    });
}

fn warnings(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let total = app.store.warnings.len() + app.profiles.warnings.len();
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::section(ui, "Load warnings");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                theme::badge(ui, &total.to_string(), theme::RED, theme::RED_DIM);
            });
        });
        ui.add_space(6.0);
        for warning in app.store.warnings.iter().chain(&app.profiles.warnings) {
            ui.label(
                RichText::new(format!("· {warning}"))
                    .size(theme::T_XS)
                    .color(theme::RED),
            );
        }
    });
}

fn danger(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Reset");
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Removes all saved macros from the library folder and restores the three sample macros.",
            )
            .size(theme::T_SM)
            .color(theme::MUTED),
        );
        ui.add_space(10.0);
        if ui
            .add_sized([ui.available_width(), 32.0], theme::danger("Reset macro library"))
            .clicked()
        {
            app.request_reset();
        }
    });
}
