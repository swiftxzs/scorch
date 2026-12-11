use eframe::egui::{self, Align, Layout, RichText};

use crate::app::{IgnixApp, ToastKind};
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(
        ui,
        "About",
        "Clean-room reconstruction · not affiliated with the vendor",
        |ui| {
            theme::badge(ui, "OFFLINE-FIRST", theme::TEAL, theme::TEAL_DIM);
        },
    );

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_max_width(920.0);
            hero(ui);
            ui.add_space(10.0);
            facts(ui);
            ui.add_space(10.0);
            fidelity(ui);
            ui.add_space(10.0);
            links(app, ui);
            ui.add_space(10.0);
            disclaimer(ui);
            ui.add_space(20.0);
        });
}

fn hero(ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::logo(ui, 52.0);
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("Scorch").size(20.0).color(theme::TEXT).strong());
                ui.label(
                    RichText::new(format!(
                        "Control app for the IGNIX F7 Xtreme  ·  v{}",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .font(theme::mono(11.0))
                    .color(theme::MUTED),
                );
            });
        });
        ui.add_space(10.0);
        ui.label(
            RichText::new(
                "Scorch configures the IGNIX F7 Xtreme over USB HID: DPI stages, polling rate, sensor options, button assignments, power settings and macros. Lighting was dropped because the mouse does not accept it over HID. The macro grammar, key names and Compx container come from the original 32-bit executable, its matching PDB, and Capstone disassembly. The UI is a new design in Rust + egui, not a copy of the Qt layout.",
            )
            .size(11.5)
            .color(theme::MID),
        );
    });
}

fn facts(ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Recovered engineering");
        ui.add_space(4.0);
        egui::Grid::new("about_facts")
            .num_columns(2)
            .spacing([16.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                fact(ui, "Investigation findings", "11 cited findings");
                fact(ui, "x86 PDB functions", "4,185");
                fact(ui, "x64 PDB functions", "22,112");
                fact(ui, "Engine detections", "3,465 · 2,598 exact PDB matches");
                fact(
                    ui,
                    "Macro key names",
                    "Recovered from Macro::ByteToString @ 0x417a70",
                );
                fact(ui, "Macro reader", "Macro::ReadListDataB @ 0x41a4b0");
                fact(ui, "Macro writer", "Macro::SaveListDataB @ 0x41af10");
                fact(ui, "Compx export", "Macro::ExPortMacro @ 0x418ac0");
                fact(ui, "Compx import", "Macro::InPortMacro @ 0x418ee0");
                fact(
                    ui,
                    "Known defect",
                    "const char* marker vs QString read (U+3000)",
                );
            });
    });
}

fn fact(ui: &mut egui::Ui, key: &str, value: &str) {
    ui.label(RichText::new(key).size(10.2).color(theme::MUTED));
    ui.label(
        RichText::new(value)
            .size(10.2)
            .color(theme::MID)
            .family(egui::FontFamily::Monospace),
    );
    ui.end_row();
}

fn fidelity(ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Fidelity notes");
        ui.add_space(3.0);
        bullet(
            ui,
            "Exact: the .ini line grammar, header codes (0xFF/0xFE/0xFD and 1–250), key names and the Compx field layout.",
        );
        bullet(
            ui,
            "Exact: the export/import asymmetry is preserved on write and repaired leniently on read; import notes surface every repair.",
        );
        bullet(
            ui,
            "Modelled: key hold times and the trailing 0/1 marker get first-class editing; the original exposed them as list rows only.",
        );
        bullet(
            ui,
            "Simplified: Compx icons are written as empty fields and skipped on import, so icon artwork is not round-tripped.",
        );
        bullet(
            ui,
            "Simplified: the catalog is catalog.json rather than the original ListMain widget state, so ordering is explicit.",
        );
        bullet(
            ui,
            "Mocked: every HID write stays in-process. There is no device discovery, no USB traffic and no firmware operation.",
        );
    });
}

fn bullet(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 14.0), egui::Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 2.2, theme::ACCENT);
        ui.label(RichText::new(text).size(10.0).color(theme::MUTED));
    });
    ui.add_space(2.0);
}

fn links(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Artifacts");
        ui.add_space(3.0);
        let data_path = app.store.dir.display().to_string();
        ui.horizontal_wrapped(|ui| {
            if ui.add(theme::ghost_small("Copy data path")).clicked() {
                ui.ctx().copy_text(data_path.clone());
                app.notify(ToastKind::Info, "Data path copied");
            }
            if ui.add(theme::ghost_small("Open macro editor")).clicked() {
                app.select_page(crate::app::Page::Macros);
            }
        });
        ui.add_space(5.0);
        ui.label(
            RichText::new(data_path)
                .size(9.2)
                .color(theme::FAINT)
                .family(egui::FontFamily::Monospace),
        );
    });
}

fn disclaimer(ui: &mut egui::Ui) {
    ui.label(
        RichText::new(
            "Not affiliated with IGNIX or its manufacturer. No original binary, icon, font or UI asset is redistributed. This is an independent interoperability project; use it at your own risk.",
        )
        .size(9.2)
        .color(theme::FAINT),
    );
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("RUST 1.100 · EGUI 0.38 · RFD 0.18")
                .size(8.0)
                .color(theme::FAINT)
                .family(egui::FontFamily::Monospace),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new("v0.1.0")
                    .size(8.0)
                    .color(theme::FAINT)
                    .family(egui::FontFamily::Monospace),
            );
        });
    });
}
