use eframe::egui::{self, Align, Layout, RichText};

use crate::app::{IgnixApp, ToastKind};
use crate::hid::HidBackend;
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(
        ui,
        "Settings",
        "Storage, editor defaults and the device connection",
        |ui| {
            theme::badge(ui, "LOCAL ONLY", theme::TEAL, theme::TEAL_DIM);
        },
    );

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.columns(2, |columns| {
                columns[0].set_width((width - 12.0) / 2.0);
                columns[1].set_width((width - 12.0) / 2.0);
                storage(app, &mut columns[0]);
                columns[0].add_space(10.0);
                defaults(app, &mut columns[0]);
                columns[0].add_space(10.0);
                warnings(app, &mut columns[0]);

                mock(app, &mut columns[1]);
                columns[1].add_space(10.0);
                about_storage(&mut columns[1]);
                columns[1].add_space(10.0);
                danger(app, &mut columns[1]);
            });
            ui.add_space(18.0);
            ui.label(
                RichText::new(
                    "Settings are written to settings.json next to catalog.json. Changes apply immediately.",
                )
                .size(9.0)
                .color(theme::FAINT),
            );
            ui.add_space(8.0);
        });
}

fn storage(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Storage");
        ui.add_space(2.0);
        let path = app.store.dir.display().to_string();
        ui.label(
            RichText::new(&path)
                .size(10.2)
                .color(theme::MID)
                .family(egui::FontFamily::Monospace),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if ui.add(theme::ghost_small("Copy path")).clicked() {
                ui.ctx().copy_text(path.clone());
                app.notify(ToastKind::Info, "Data folder path copied");
            }
            if ui.add(theme::ghost_small("Reload")).clicked() {
                app.save_dirty();
                app.store.reload();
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
                app.notify(
                    ToastKind::Ok,
                    format!("Reloaded {} macros", app.store.macros.len()),
                );
                for warning in app.store.warnings.clone() {
                    app.log(ToastKind::Err, warning);
                }
            }
            if ui.add(theme::ghost_small("Save all")).clicked() {
                app.save_dirty();
                match app.store.save_all() {
                    Ok(()) => app.notify(ToastKind::Ok, "Saved every macro and the catalog"),
                    Err(err) => app.notify(ToastKind::Err, format!("Save failed: {err}")),
                }
            }
            if ui.add(theme::ghost_small("Export all")).clicked() {
                app.export_all();
            }
        });
        ui.add_space(6.0);
        theme::hairline(ui);
        theme::key_value(ui, "Catalog", "catalog.json");
        theme::key_value(ui, "Macros", "<name>.ini");
        theme::key_value(ui, "Settings", "settings.json");
    });
}

fn defaults(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Editor defaults");
        ui.add_space(4.0);
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new("New delay").size(11.0).color(theme::MUTED));
            if ui
                .add(
                    egui::DragValue::new(&mut app.settings.default_delay_ms)
                        .range(1..=600_000)
                        .speed(5.0)
                        .suffix(" ms"),
                )
                .changed()
            {
                changed = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("New key hold").size(11.0).color(theme::MUTED));
            if ui
                .add(
                    egui::DragValue::new(&mut app.settings.default_hold_ms)
                        .range(1..=600_000)
                        .speed(5.0)
                        .suffix(" ms"),
                )
                .changed()
            {
                changed = true;
            }
        });
        if ui
            .checkbox(&mut app.settings.confirm_delete, "Confirm before delete")
            .changed()
        {
            changed = true;
        }
        if changed {
            app.save_settings();
        }
        ui.label(
            RichText::new("Defaults are used by “+ Delay” and “+ Key” in the macro editor.")
                .size(9.0)
                .color(theme::FAINT),
        );
    });
}

fn mock(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let real = app.device.is_real();
        theme::section(ui, if real { "Device" } else { "Mock device" });
        ui.add_space(4.0);
        let mut connected = app.device.connected();
        if !real
            && ui
                .checkbox(&mut connected, "Device connected (simulated)")
                .changed()
        {
            app.device.set_connected(connected);
            if connected {
                app.notify(ToastKind::Ok, "Mock device reconnected");
            } else {
                app.notify(ToastKind::Info, "Mock device disconnected");
            }
        }
        ui.add_space(4.0);
        theme::key_value(ui, "Model", app.device.name());
        theme::key_value(ui, "Firmware", app.device.firmware());
        theme::key_value(ui, "Serial", app.device.serial());
        theme::key_value(ui, "Battery", &format!("{}%", app.device.battery()));
        theme::key_value(ui, "Backend", app.device.backend_label());
        ui.add_space(4.0);
        ui.label(
            RichText::new(if real {
                "The receiver is read every 3 seconds. DPI and polling are written to the mouse's flash and read back to confirm."
            } else {
                "No receiver was found, so changes go to a simulated mouse. Turn it off to test error handling."
            })
            .size(11.0)
            .color(theme::FAINT),
        );
    });
}

fn about_storage(ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "What lives here");
        ui.add_space(2.0);
        ui.label(
            RichText::new(
                "catalog.json is the replica’s ListMain equivalent: an ordered list of macro names. Each macro body is a recovered line-format .ini file. The original’s catalog came from SaveListData(\"ListMain\"); we keep JSON so the order survives edits.",
            )
            .size(10.0)
            .color(theme::MUTED),
        );
        ui.add_space(6.0);
        theme::key_value(ui, "Compx exports", "user-chosen folder");
        theme::key_value(ui, "INI exports", "user-chosen folder");
        theme::key_value(ui, "Writes on exit", "dirty macro + settings");
    });
}

fn warnings(app: &mut IgnixApp, ui: &mut egui::Ui) {
    if app.store.warnings.is_empty() {
        return;
    }
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::section(ui, "Load warnings");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                theme::badge(
                    ui,
                    &format!("{}", app.store.warnings.len()),
                    theme::RED,
                    theme::RED_DIM,
                );
            });
        });
        ui.add_space(2.0);
        for warning in &app.store.warnings {
            ui.label(
                RichText::new(format!("· {warning}"))
                    .size(9.3)
                    .color(theme::RED),
            );
        }
    });
}

fn danger(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Danger zone");
        ui.add_space(2.0);
        ui.label(
            RichText::new(
                "Reset removes the replica macros from the data folder and restores the three demo sequences.",
            )
            .size(9.5)
            .color(theme::MUTED),
        );
        ui.add_space(6.0);
        if ui
            .add_sized([ui.available_width(), 32.0], theme::danger("Reset macro library"))
            .clicked()
        {
            app.request_reset();
        }
    });
}
