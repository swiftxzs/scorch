//! DPI stages, polling rate and sensor settings.

use eframe::egui::{self, Align, Layout, RichText};

use crate::app::IgnixApp;
use crate::hid::POLLING_RATES;
use crate::mouse::{
    DPI_SLOTS, FINE_DPI_MAX, LOD_OPTIONS, MAX_WRITE_DPI, PERFORMANCE_TIMES, SENSOR_MODES,
    round_dpi, sensor_mode_label,
};
use crate::theme;

const PRESETS: [u32; 7] = [400, 800, 1600, 2400, 3200, 6400, 12_800];

/// Apply / Revert controls shared by every page that edits mouse settings.
pub fn header_actions(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let modified = app.device_modified();
    let label = if app.applying {
        "Applying…"
    } else {
        "Apply to mouse"
    };
    let can_apply = modified && app.device.connected() && !app.applying;
    let apply = ui
        .add_enabled(can_apply, theme::primary(label))
        .on_disabled_hover_text(if app.applying {
            "Writing settings to the mouse…"
        } else if !app.device.connected() {
            "Connect and wake the mouse to apply settings."
        } else {
            "No unapplied changes."
        });
    if apply.clicked() {
        app.apply_device();
    }
    if modified && !app.applying {
        if ui.add(theme::ghost("Revert")).clicked() {
            app.revert_device();
        }
        theme::badge(ui, "UNAPPLIED", theme::AMBER, theme::AMBER_DIM);
    }
}

/// Shown instead of a settings page until the mouse has been read once.
/// Returns true when the page should stop drawing.
pub fn waiting_for_mouse(app: &IgnixApp, ui: &mut egui::Ui) -> bool {
    if app.device.loaded() {
        return false;
    }
    let note = app.device.status_note();
    let (heading, body) = match note {
        Some(n) if n.contains("Connecting") => (
            "Connecting to mouse…",
            "Reading settings from the receiver or USB cable.",
        ),
        Some(n) if n.contains("unplugged") => (
            "Receiver or cable unplugged",
            "Plug in the 2.4 GHz receiver or USB cable. Settings will load automatically.",
        ),
        _ => (
            "Waiting for the mouse",
            "Move the mouse or click a button to wake it. Settings will load automatically.",
        ),
    };
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.add_space(16.0);
            theme::mouse_photo(ui, 220.0, true);
            ui.add_space(14.0);
            ui.label(
                RichText::new(heading)
                    .size(theme::T_SUB)
                    .color(theme::TEXT)
                    .strong(),
            );
            ui.label(RichText::new(body).size(theme::T_SM).color(theme::MUTED));
            ui.add_space(16.0);
        });
    });
    true
}

pub fn show_dpi(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(ui, "DPI & Sensor", |ui| header_actions(app, ui));
    if waiting_for_mouse(app, ui) {
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_enabled_ui(!app.applying, |ui| {
                stages(app, ui);
                ui.add_space(12.0);
                let total = ui.available_width();
                let left = ((total - 12.0) * 0.52).max(330.0);
                let right = (total - left - 12.0).max(300.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(left);
                        stage_editor(app, ui);
                    });
                    ui.add_space(12.0 - ui.spacing().item_spacing.x);
                    ui.vertical(|ui| {
                        ui.set_width(right);
                        polling(app, ui);
                        ui.add_space(12.0);
                        sensor(app, ui);
                    });
                });
            });
            ui.add_space(18.0);
        });
}

fn stages(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::section(ui, "DPI stages");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for n in (1..=DPI_SLOTS).rev() {
                    if theme::segment(ui, &n.to_string(), app.draft.stage_count == n, 28.0)
                        .clicked()
                    {
                        app.draft.stage_count = n;
                        app.draft.active_stage = app.draft.active_stage.min(n - 1);
                        app.select_edit_stage(app.edit_stage);
                    }
                }
                ui.label(RichText::new("Count").size(theme::T_SM).color(theme::MUTED));
            });
        });
        ui.add_space(10.0);
        let stages: Vec<(u32, [u8; 3])> = app.draft.stages[..app.draft.stage_count]
            .iter()
            .map(|s| (s.x, s.color))
            .collect();
        if let Some(i) = theme::stage_strip(
            ui,
            &stages,
            app.draft.active_stage,
            Some(app.edit_stage),
            132.0,
        ) {
            app.select_edit_stage(i);
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new("Click a stage to edit it. The DPI button on the mouse cycles stages.")
                .size(theme::T_XS)
                .color(theme::FAINT),
        );
    });
}

fn stage_editor(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let i = app.edit_stage.min(app.draft.stage_count.saturating_sub(1));
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::section(ui, &format!("Stage {}", i + 1));
            if i == app.draft.active_stage {
                theme::badge(ui, "ACTIVE", theme::ACCENT, theme::ACCENT_SOFT);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.checkbox(&mut app.linked_dpi, "Same X and Y").changed() && app.linked_dpi {
                    app.draft.stages[i].y = app.draft.stages[i].x;
                }
            });
        });
        let linked = app.linked_dpi;
        let stage = &mut app.draft.stages[i];
        ui.horizontal(|ui| {
            ui.label(theme::figure(stage.x.to_string(), theme::T_HERO));
            ui.add_space(2.0);
            ui.label(RichText::new("DPI").size(theme::T_SM).color(theme::MUTED));
            if !linked {
                ui.label(
                    RichText::new(format!("× {} Y", stage.y))
                        .size(theme::T_SM)
                        .color(theme::MUTED),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.color_edit_button_srgb(&mut stage.color);
                ui.label(RichText::new("Color").size(theme::T_SM).color(theme::MUTED));
            });
        });
        ui.add_space(8.0);

        let slider_width = (ui.available_width() - 120.0).max(120.0);
        ui.spacing_mut().slider_width = slider_width;
        if axis(ui, if linked { "DPI" } else { "X" }, &mut stage.x) && linked {
            stage.y = stage.x;
        }
        if !linked {
            ui.add_space(4.0);
            axis(ui, "Y", &mut stage.y);
        }

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            for preset in PRESETS {
                let selected = stage.x == preset && stage.y == preset;
                if theme::segment(ui, &preset.to_string(), selected, 54.0).clicked() {
                    stage.x = preset;
                    stage.y = preset;
                }
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let is_active = i == app.draft.active_stage;
            if ui
                .add_enabled(!is_active, theme::ghost("Make active stage"))
                .clicked()
            {
                app.draft.active_stage = i;
            }
            ui.label(
                RichText::new(format!(
                    "50–{FINE_DPI_MAX} in 50 steps · up to {MAX_WRITE_DPI} in 100 steps"
                ))
                .size(theme::T_XS)
                .color(theme::FAINT),
            );
        });
    });
}

/// Slider plus exact entry for one axis. Returns true when it changed.
fn axis(ui: &mut egui::Ui, label: &str, value: &mut u32) -> bool {
    let before = *value;
    ui.horizontal(|ui| {
        ui.add_sized(
            [28.0, 20.0],
            egui::Label::new(RichText::new(label).size(theme::T_XS).color(theme::MUTED)),
        );
        let slider = ui.add(
            egui::Slider::new(value, 50..=MAX_WRITE_DPI)
                .step_by(50.0)
                .logarithmic(true)
                .clamping(egui::SliderClamping::Edits)
                .show_value(false),
        );
        let drag = ui.add(
            egui::DragValue::new(value)
                .range(50..=MAX_WRITE_DPI)
                .clamp_existing_to_range(false)
                .speed(25.0),
        );
        if drag.lost_focus() || drag.drag_stopped() {
            *value = round_dpi(*value).unwrap_or(MAX_WRITE_DPI);
        }
        if slider.changed() {
            *value = round_dpi(*value).unwrap_or(MAX_WRITE_DPI);
        }
    });
    *value != before
}

fn polling(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Polling rate");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(theme::figure(app.draft.polling.to_string(), theme::T_HERO));
            ui.label(RichText::new("Hz").size(theme::T_SM).color(theme::MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} ms report interval",
                        (1000.0 / app.draft.polling.max(1) as f32 * 1000.0).round() / 1000.0
                    ))
                    .size(theme::T_XS)
                    .color(theme::MUTED),
                );
            });
        });
        ui.add_space(8.0);
        let gaps = (POLLING_RATES.len() - 1) as f32 * ui.spacing().item_spacing.x;
        let width = ((ui.available_width() - gaps) / POLLING_RATES.len() as f32).max(40.0);
        ui.horizontal(|ui| {
            for hz in POLLING_RATES {
                let label = if hz >= 1000 {
                    format!("{}K", hz / 1000)
                } else {
                    hz.to_string()
                };
                if theme::segment(ui, &label, app.draft.polling == hz, width).clicked() {
                    app.draft.polling = hz;
                }
            }
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new("Rates above 1000 Hz use more CPU and battery.")
                .size(theme::T_XS)
                .color(theme::FAINT),
        );
    });
}

fn sensor(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let d = &mut app.draft;
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Sensor");
        ui.add_space(8.0);
        theme::setting_row(
            ui,
            "Sensor mode",
            "HP tracks better and uses more power. Wired always uses Corded mode.",
            |ui| {
                egui::ComboBox::from_id_salt("sensor_mode")
                    .selected_text(sensor_mode_label(d.sensor_mode))
                    .width(155.0)
                    .show_ui(ui, |ui| {
                        for (label, v) in SENSOR_MODES {
                            if ui.selectable_label(d.sensor_mode == v, label).clicked() {
                                d.sensor_mode = v;
                            }
                        }
                    });
            },
        );
        theme::setting_row(
            ui,
            "Lift-off distance",
            "Height at which tracking stops.",
            |ui| {
                theme::choice(ui, "lod", &mut d.lod, &LOD_OPTIONS, 90.0);
            },
        );
        theme::setting_row(
            ui,
            "Highest performance",
            "Keeps the sensor at full power after you stop moving.",
            |ui| {
                theme::toggle(ui, &mut d.performance);
                ui.add_enabled_ui(d.performance, |ui| {
                    theme::choice(
                        ui,
                        "perf_time",
                        &mut d.performance_time,
                        &PERFORMANCE_TIMES,
                        80.0,
                    );
                });
            },
        );
        theme::hairline(ui);
        ui.add_space(6.0);
        theme::setting_row(
            ui,
            "20K FPS scanning",
            "Reads 20,000 frames per second. Smoother at speed, shorter battery life.",
            |ui| {
                theme::toggle(ui, &mut d.fps_20k);
            },
        );
        theme::setting_row(
            ui,
            "Motion sync",
            "Lines sensor reads up with USB polls for steadier tracking.",
            |ui| {
                theme::toggle(ui, &mut d.motion_sync);
            },
        );
        theme::setting_row(
            ui,
            "Ripple control",
            "Smooths jitter at high DPI, adds slight delay.",
            |ui| {
                theme::toggle(ui, &mut d.ripple);
            },
        );
        theme::setting_row(
            ui,
            "Angle snapping",
            "Straightens nearly horizontal or vertical movement.",
            |ui| {
                theme::toggle(ui, &mut d.angle_snap);
            },
        );
    });
}
