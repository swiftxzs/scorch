use eframe::egui::{self, Align, Layout, RichText};

use crate::app::{IgnixApp, Page};
use crate::mouse::{LOD_OPTIONS, SLEEP_TIMES, sensor_mode_label};
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(ui, "Overview", |_| {});

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            hero(app, ui);
            ui.add_space(12.0);
            let total = ui.available_width();
            let left = ((total - 12.0) * 0.62).max(340.0);
            let right = (total - left - 12.0).max(240.0);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(left);
                    stages(app, ui);
                    ui.add_space(12.0);
                    profiles_card(app, ui);
                });
                ui.add_space(12.0 - ui.spacing().item_spacing.x);
                ui.vertical(|ui| {
                    ui.set_width(right);
                    summary(app, ui);
                });
            });
            ui.add_space(18.0);
        });
}

/// Mouse picture, connection, and the three primary figures.
fn hero(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let connected = app.device.connected();
    let real = app.device.is_real();
    let loaded = app.device.loaded();
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            theme::mouse_photo(ui, 210.0, !connected);
            ui.add_space(32.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    theme::dot(ui, if connected { theme::GREEN } else { theme::RED }, 7.0);
                    let state = match (real, connected) {
                        (true, true) => format!("Connected · {}", app.device.backend_label()),
                        (true, false) => "Offline".to_owned(),
                        (false, _) => "Simulated · no receiver".to_owned(),
                    };
                    ui.label(
                        RichText::new(state.to_uppercase())
                            .size(theme::T_XS)
                            .color(if connected {
                                theme::GREEN
                            } else {
                                theme::MUTED
                            })
                            .extra_letter_spacing(0.8),
                    );
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(app.device.name())
                        .size(theme::T_HEAD)
                        .color(theme::TEXT)
                        .strong(),
                );
                let detail = match (real, connected) {
                    (true, true) => format!(
                        "Firmware {}  ·  {:.2} V",
                        app.device.firmware(),
                        app.device.battery_mv() as f32 / 1000.0
                    ),
                    (true, false) => app
                        .device
                        .status_note()
                        .unwrap_or("The mouse is asleep or out of range. Move it to wake it.")
                        .to_owned(),
                    (false, _) => {
                        "No receiver found. Plug it in and Scorch connects automatically."
                            .to_owned()
                    }
                };
                ui.label(RichText::new(detail).size(theme::T_SM).color(theme::MUTED));
                ui.add_space(20.0);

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
                        let battery = connected.then(|| app.device.battery().min(100));
                        theme::metric(
                            ui,
                            "Battery",
                            &battery.map_or("—".to_owned(), |b| b.to_string()),
                            if battery.is_some() { "%" } else { "" },
                            "",
                        );
                        if let Some(b) = battery {
                            ui.add_space(4.0);
                            theme::battery_bar(ui, b, 110.0);
                        }
                    });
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
        ui.add_space(10.0);
        let levels = app.device.dpi_levels();
        if !app.device.loaded() || levels.is_empty() {
            let msg = app
                .device
                .status_note()
                .unwrap_or("Wake the mouse to read its DPI stages.");
            ui.label(RichText::new(msg).size(theme::T_SM).color(theme::MUTED));
        } else {
            let stages: Vec<(u32, [u8; 3])> = app.device.config().stages[..levels.len()]
                .iter()
                .map(|s| (s.x, s.color))
                .collect();
            if let Some(clicked) =
                theme::stage_strip(ui, &stages, app.device.dpi_index(), None, 134.0)
            {
                app.select_edit_stage(clicked);
                app.select_page(Page::Dpi);
            }
        }
    });
}

fn summary(app: &IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Configuration");
        ui.add_space(10.0);
        if !app.device.loaded() {
            ui.label(
                RichText::new("Waiting for mouse settings.")
                    .size(theme::T_SM)
                    .color(theme::MUTED),
            );
            return;
        }
        let cfg = app.device.config();
        let mode = sensor_mode_label(cfg.sensor_mode);
        let lod = LOD_OPTIONS
            .iter()
            .find(|(_, v)| *v == cfg.lod)
            .map_or("Custom", |(l, _)| *l);
        let sleep = SLEEP_TIMES
            .iter()
            .find(|(_, v)| *v == cfg.sleep_time)
            .map_or("Custom", |(l, _)| *l);
        ui.spacing_mut().item_spacing.y = 7.0;
        theme::key_value(ui, "Sensor mode", mode);
        theme::key_value(ui, "Lift-off distance", lod);
        theme::key_value(
            ui,
            "Motion sync",
            if cfg.motion_sync { "On" } else { "Off" },
        );
        theme::key_value(
            ui,
            "20K FPS scanning",
            if cfg.fps_20k { "On" } else { "Off" },
        );
        theme::key_value(ui, "Sleep timer", sleep);
        theme::key_value(
            ui,
            "Long-distance mode",
            if cfg.long_range { "On" } else { "Off" },
        );
    });
}

fn profiles_card(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let mut apply_idx = None;
    let mut delete_idx = None;
    let mut save_new = false;

    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Profiles");
        ui.add_space(8.0);
        if app.profiles.profiles.is_empty() {
            ui.label(
                RichText::new(
                    "Save your current mouse settings as a preset for one-click switching.",
                )
                .size(theme::T_SM)
                .color(theme::MUTED),
            );
        } else {
            ui.horizontal_wrapped(|ui| {
                for (i, p) in app.profiles.profiles.iter().enumerate() {
                    let is_current = &p.config == app.device.config();
                    let label = format!("{} ({} Hz)", p.name, p.config.polling);
                    if ui
                        .add_enabled(
                            !app.applying,
                            if is_current {
                                theme::primary(label)
                            } else {
                                theme::ghost(label)
                            },
                        )
                        .clicked()
                    {
                        apply_idx = Some(i);
                    }
                    if ui
                        .add_enabled(!app.applying, theme::ghost_small("×"))
                        .on_hover_text(format!("Delete preset {}", p.name))
                        .clicked()
                    {
                        delete_idx = Some(i);
                    }
                }
            });
        }
        ui.add_space(10.0);
        let loaded = app.device.loaded();
        let can_save = loaded && !app.applying && !app.profile_name_buf.trim().is_empty();
        ui.horizontal(|ui| {
            let input_w = (ui.available_width() - 120.0).max(120.0);
            let resp = ui.add_enabled(
                loaded && !app.applying,
                egui::TextEdit::singleline(&mut app.profile_name_buf)
                    .desired_width(input_w)
                    .hint_text("Profile name (e.g. Desktop, FPS)"),
            );
            if can_save && resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                save_new = true;
            }
            if ui
                .add_enabled(can_save, theme::ghost("Save preset"))
                .clicked()
            {
                save_new = true;
            }
        });
        if !loaded {
            ui.add_space(4.0);
            ui.label(
                RichText::new("Connect and wake the mouse to save a preset.")
                    .size(theme::T_XS)
                    .color(theme::FAINT),
            );
        } else if app.device_modified() {
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Unapplied edits exist; saving stores the mouse's current active settings.",
                )
                .size(theme::T_XS)
                .color(theme::FAINT),
            );
        }
    });

    if save_new {
        app.save_profile();
    }
    if let Some(i) = apply_idx {
        app.apply_profile(i);
    }
    if let Some(i) = delete_idx {
        app.delete_profile(i);
    }
}
