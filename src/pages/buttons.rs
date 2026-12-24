//! Button assignments and key response time.

use eframe::egui::{self, Align2, Color32, RichText, Sense, Stroke, pos2, vec2};

use crate::app::IgnixApp;
use crate::mouse::{BUTTON_FUNCTIONS, BUTTON_NAMES, BUTTONS, LEFT_CLICK};
use crate::pages::device::{header_actions, waiting_for_mouse};
use crate::theme;

const KEY_RESPONSE_OPTIONS: [(&str, u8); 16] = [
    ("0 ms", 0),
    ("1 ms", 1),
    ("2 ms", 2),
    ("3 ms", 3),
    ("4 ms", 4),
    ("5 ms", 5),
    ("6 ms", 6),
    ("7 ms", 7),
    ("8 ms", 8),
    ("9 ms", 9),
    ("10 ms", 10),
    ("11 ms", 11),
    ("12 ms", 12),
    ("13 ms", 13),
    ("14 ms", 14),
    ("15 ms", 15),
];

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(ui, "Buttons", |ui| header_actions(app, ui));
    if waiting_for_mouse(app, ui) {
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_enabled_ui(!app.applying, |ui| {
                let total = ui.available_width();
                let left = 270.0;
                let right = (total - left - 12.0).max(340.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(left);
                        theme::card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            mouse_diagram(ui);
                        });
                    });
                    ui.add_space(12.0 - ui.spacing().item_spacing.x);
                    ui.vertical(|ui| {
                        ui.set_width(right);
                        assignments(app, ui);
                        ui.add_space(12.0);
                        response_time(app, ui);
                    });
                });
            });
            ui.add_space(18.0);
        });
}

fn assignments(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Assignments");
        ui.add_space(8.0);
        for i in 0..BUTTONS {
            let current = app.draft.buttons[i];
            let default = BUTTON_FUNCTIONS[i].1;
            ui.horizontal(|ui| {
                number(ui, i + 1);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new(BUTTON_NAMES[i])
                            .size(theme::T_BODY)
                            .color(theme::TEXT),
                    );
                    let note = if current == default {
                        "Default".to_owned()
                    } else {
                        format!("Default: {}", default.label())
                    };
                    ui.label(RichText::new(note).size(theme::T_XS).color(theme::MUTED));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if current != default && ui.add(theme::ghost_small("Reset")).clicked() {
                        app.draft.buttons[i] = default;
                    }
                    egui::ComboBox::from_id_salt(("button_fn", i))
                        .selected_text(current.label())
                        .width(170.0)
                        .show_ui(ui, |ui| {
                            for (label, f) in BUTTON_FUNCTIONS {
                                if ui.selectable_label(current == f, label).clicked() {
                                    app.draft.buttons[i] = f;
                                }
                            }
                        });
                });
            });
            ui.add_space(8.0);
        }
        if !app.draft.buttons.contains(&LEFT_CLICK) {
            ui.label(
                RichText::new("Assign at least one button to Left click before applying.")
                    .size(theme::T_SM)
                    .color(theme::RED),
            );
        }
    });
}

fn response_time(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Key response");
        ui.add_space(8.0);
        theme::setting_row(
            ui,
            "Key response time",
            "Debounce delay before a click registers.",
            |ui| {
                theme::choice(
                    ui,
                    "key_response",
                    &mut app.draft.key_response_ms,
                    &KEY_RESPONSE_OPTIONS,
                    80.0,
                );
            },
        );
        if app.draft.key_response_ms < 3 {
            ui.label(
                RichText::new(
                    "Very short delays can cause double clicks. Raise this if that happens.",
                )
                .size(theme::T_XS)
                .color(theme::AMBER),
            );
        }
    });
}

fn number(ui: &mut egui::Ui, n: usize) {
    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
    ui.painter()
        .circle_stroke(rect.center(), 11.0, Stroke::new(1.0, theme::BORDER));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        n.to_string(),
        theme::mono(theme::T_SM),
        theme::TEXT,
    );
}

/// Photo of the mouse with each button numbered.
fn mouse_diagram(ui: &mut egui::Ui) {
    let width = ui.available_width();
    let height = 320.0;
    let photo_w = height * theme::MOUSE_PHOTO_SIZE[0] as f32 / theme::MOUSE_PHOTO_SIZE[1] as f32;
    ui.horizontal(|ui| {
        // Room on the left for the side-button markers.
        ui.add_space(((width - photo_w) / 2.0 + 14.0).max(30.0));
        let photo = theme::mouse_photo(ui, height, false);
        // Marker spots as fractions of the photo.
        let at = |fx: f32, fy: f32| {
            pos2(
                photo.left() + fx * photo.width(),
                photo.top() + fy * photo.height(),
            )
        };
        let p = ui.painter();
        let mark = |n: usize, spot: egui::Pos2, label_at: egui::Pos2| {
            if spot != label_at {
                p.line_segment(
                    [spot, label_at],
                    Stroke::new(1.0, Color32::from_white_alpha(140)),
                );
                p.circle_filled(spot, 2.5, Color32::WHITE);
            }
            p.circle_filled(label_at, 11.0, theme::ACCENT);
            p.text(
                label_at,
                Align2::CENTER_CENTER,
                n.to_string(),
                theme::mono(theme::T_SM),
                theme::ON_ACCENT,
            );
        };
        let left = at(0.27, 0.33);
        let right = at(0.75, 0.33);
        let wheel = at(0.517, 0.25);
        mark(1, left, left);
        mark(2, right, right);
        mark(3, wheel, wheel - vec2(0.0, 58.0));
        // Side buttons: 5 (forward) is the front one, 4 (back) the rear one.
        let forward = at(0.13, 0.41);
        let back = at(0.13, 0.555);
        mark(5, forward, pos2(photo.left() - 26.0, forward.y));
        mark(4, back, pos2(photo.left() - 26.0, back.y));
    });
}
