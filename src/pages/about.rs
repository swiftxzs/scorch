use eframe::egui::{self, RichText};

use crate::app::{IgnixApp, ToastKind};
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(ui, "About", |_| {});

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_max_width(760.0);
            hero(ui);
            ui.add_space(12.0);
            details(app, ui);
            ui.add_space(12.0);
            ui.label(
                RichText::new(
                    "Unofficial project. Not affiliated with or endorsed by VortexSeries. Settings are written directly to the mouse's flash memory; use at your own risk.",
                )
                .size(theme::T_XS)
                .color(theme::FAINT),
            );
            ui.add_space(18.0);
        });
}

fn hero(ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::logo(ui, 44.0);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Scorch")
                        .size(theme::T_HEAD)
                        .color(theme::TEXT)
                        .strong(),
                );
                ui.label(
                    RichText::new(format!(
                        "{} configurator  ·  v{}",
                        crate::hid_real::MOUSE_NAME,
                        env!("CARGO_PKG_VERSION")
                    ))
                    .size(theme::T_SM)
                    .color(theme::MUTED),
                );
            });
        });
        ui.add_space(12.0);
        ui.label(
            RichText::new(
                "Scorch talks directly to the VortexSeries IGNIX Xtreme F7 Extreme over USB HID (2.4 GHz receiver or cable). Only changed settings are written to flash, and every write is read back to confirm. Runs completely offline with no background service.",
            )
            .size(theme::T_SM)
            .color(theme::MID),
        );
    });
}

fn details(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Details");
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        theme::key_value(ui, "Manufacturer", crate::hid_real::MANUFACTURER);
        theme::key_value(ui, "Device", crate::hid_real::MOUSE_NAME);
        theme::key_value(ui, "USB IDs", "3554:F517 (receiver) · 3554:F515 (wired)");
        theme::key_value(ui, "License", "MIT (Inter font: SIL OFL 1.1)");
        theme::key_value(ui, "Data folder", &app.store.dir.display().to_string());
        ui.add_space(8.0);
        let data_path = app.store.dir.display().to_string();
        if ui
            .add(theme::ghost_small("Copy data folder path"))
            .clicked()
        {
            ui.ctx().copy_text(data_path);
            app.notify(ToastKind::Info, "Data folder path copied");
        }
    });
}
