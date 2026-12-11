use eframe::egui::{self, Align, Layout, RichText};

use crate::app::{IgnixApp, Page};
use crate::hid::HidBackend;
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(ui, "Overview", "Your mouse at a glance", |_| {});

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            hero(app, ui);
            ui.add_space(12.0);
            let total = ui.available_width();
            let left = ((total - 12.0) * 0.58).max(320.0);
            let right = (total - left - 12.0).max(240.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(left);
                    stages(app, ui);
                });
                ui.add_space(12.0 - ui.spacing().item_spacing.x);
                ui.vertical(|ui| {
                    ui.set_width(right);
                    activity(app, ui);
                });
            });
            ui.add_space(18.0);
        });
}

/// Mouse picture, connection, and the three figures that matter.
fn hero(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let connected = app.device.connected();
    let real = app.device.is_real();
    let loaded = app.device.loaded();
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            theme::mouse_photo(ui, 250.0, !connected);
            ui.add_space(36.0);
            ui.vertical(|ui| {
                ui.add_space(10.0);
                // Connection line.
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    theme::dot(ui, if connected { theme::ACCENT } else { theme::RED }, 7.0);
                    let state = match (real, connected) {
                        (true, true) => format!("Connected · {}", app.device.backend_label()),
                        (true, false) => "Offline".to_owned(),
                        (false, _) => "Simulated · no receiver".to_owned(),
                    };
                    ui.label(
                        RichText::new(state.to_uppercase())
                            .font(theme::mono(10.5))
                            .color(if connected {
                                theme::ACCENT
                            } else {
                                theme::MUTED
                            })
                            .extra_letter_spacing(0.8),
                    );
                });
                ui.add_space(2.0);
                ui.label(
                    RichText::new(app.device.name())
                        .size(26.0)
                        .color(theme::TEXT)
                        .strong(),
                );
                let detail = match (real, connected) {
                    (true, true) => format!(
                        "Firmware {}  ·  {:.2} V",
                        app.device.firmware(),
                        app.device.real().map_or(0, |r| r.battery_mv()) as f32 / 1000.0
                    ),
                    (true, false) => app
                        .device
                        .status_note()
                        .unwrap_or("The mouse is asleep or out of range. Move it to wake it.")
                        .to_owned(),
                    (false, _) => {
                        "No receiver found. Plug it in and Scorch connects on its own.".to_owned()
                    }
                };
                ui.label(
                    RichText::new(detail)
                        .font(theme::mono(11.0))
                        .color(theme::MUTED),
                );
                ui.add_space(22.0);

                // DPI · Polling · Battery.
                let (dpi, _) = app.device.dpi();
                let levels = app.device.dpi_levels();
                let hz = app.device.polling();
                let known = loaded && dpi > 0 && !levels.is_empty();
                let hz_known = loaded && hz > 0;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 40.0;
                    theme::metric(
                        ui,
                        "DPI",
                        &if known {
                            dpi.to_string()
                        } else {
                            "—".to_owned()
                        },
                        "",
                        &if known {
                            format!("Stage {} of {}", app.device.dpi_index() + 1, levels.len())
                        } else {
                            "Not read yet".to_owned()
                        },
                    );
                    theme::metric(
                        ui,
                        "Polling",
                        &if hz_known {
                            hz.to_string()
                        } else {
                            "—".to_owned()
                        },
                        if hz_known { "Hz" } else { "" },
                        &if hz_known {
                            format!(
                                "{} ms interval",
                                (1000.0 / hz as f32 * 1000.0).round() / 1000.0
                            )
                        } else {
                            "Not read yet".to_owned()
                        },
                    );
                    ui.vertical(|ui| {
                        let battery = (connected || !real).then(|| app.device.battery().min(100));
                        theme::metric(
                            ui,
                            "Battery",
                            &battery.map_or("—".to_owned(), |b| b.to_string()),
                            if battery.is_some() { "%" } else { "" },
                            "",
                        );
                        if let Some(b) = battery {
                            theme::battery_bar(ui, b, 110.0);
                        }
                    });
                });
                ui.add_space(22.0);
                ui.horizontal(|ui| {
                    if ui.add(theme::primary("Adjust DPI")).clicked() {
                        app.select_page(Page::Dpi);
                    }
                    if ui.add(theme::ghost("Buttons")).clicked() {
                        app.select_page(Page::Buttons);
                    }
                    if ui.add(theme::ghost("Macros")).clicked() {
                        app.select_page(Page::Macros);
                    }
                });
            });
        });
    });
}

fn stages(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::section(ui, "DPI stages");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if app.device.loaded() && ui.add(theme::ghost_small("Edit")).clicked() {
                    app.select_page(Page::Dpi);
                }
            });
        });
        ui.add_space(8.0);
        let levels = app.device.dpi_levels();
        if !app.device.loaded() || levels.is_empty() {
            ui.label(
                RichText::new("Wake the mouse to read its DPI stages.")
                    .size(12.0)
                    .color(theme::MUTED),
            );
        } else {
            let stages: Vec<(u32, [u8; 3])> = app.device.config().stages[..levels.len()]
                .iter()
                .map(|s| (s.x, s.color))
                .collect();
            theme::stage_strip(ui, &stages, app.device.dpi_index(), None, 124.0);
        }
    });
}

fn activity(app: &IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(160.0);
        theme::section(ui, "Activity");
        ui.add_space(8.0);
        if app.log.is_empty() {
            ui.label(RichText::new("Nothing yet.").size(12.0).color(theme::MUTED));
            return;
        }
        ui.spacing_mut().item_spacing.y = 6.0;
        for entry in app.log.iter().rev().take(6) {
            ui.horizontal(|ui| {
                theme::dot(ui, entry.kind.color(), 5.0);
                ui.label(
                    RichText::new(&entry.time)
                        .font(theme::mono(10.5))
                        .color(theme::FAINT),
                );
                ui.add(
                    egui::Label::new(RichText::new(&entry.text).size(12.0).color(theme::MID))
                        .truncate(),
                )
                .on_hover_text(&entry.text);
            });
        }
    });
}
