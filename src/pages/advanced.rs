//! Power, wireless range and tracking angle.

use eframe::egui::{self, Align2, CornerRadius, RichText, Sense, Stroke, pos2, vec2};

use crate::app::IgnixApp;
use crate::mouse::{ANGLE_RANGE, SLEEP_TIMES};
use crate::pages::device::{header_actions, waiting_for_mouse};
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(ui, "Power & Advanced", |ui| header_actions(app, ui));
    if waiting_for_mouse(app, ui) {
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_enabled_ui(!app.applying, |ui| {
                theme::card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    theme::section(ui, "Power & wireless");
                    ui.add_space(8.0);
                    theme::setting_row(
                        ui,
                        "Sleep timer",
                        "Idle time before the mouse sleeps and turns off its LEDs.",
                        |ui| {
                            theme::choice(
                                ui,
                                "sleep_time",
                                &mut app.draft.sleep_time,
                                &SLEEP_TIMES,
                                90.0,
                            );
                        },
                    );
                    theme::setting_row(
                        ui,
                        "Long-distance mode",
                        "Stronger signal and interference resistance at range. Shortens battery life.",
                        |ui| {
                            theme::toggle(ui, &mut app.draft.long_range);
                        },
                    );
                });
                ui.add_space(12.0);
                angle(app, ui);
            });
            ui.add_space(18.0);
        });
}

fn angle(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::section(ui, "Sensor angle");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if app.draft.angle != 0 && ui.add(theme::ghost_small("Reset to 0°")).clicked() {
                    app.draft.angle = 0;
                }
            });
        });
        ui.label(
            RichText::new(
                "Compensates for holding the mouse at a tilt so sideways swipes move horizontally.",
            )
            .size(theme::T_SM)
            .color(theme::MUTED),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            preview(ui, app.draft.angle);
            ui.add_space(16.0);
            ui.vertical(|ui| {
                ui.add_space(30.0);
                ui.label(theme::figure(
                    if app.draft.angle == 0 {
                        "0°".to_owned()
                    } else {
                        format!("{:+}°", app.draft.angle)
                    },
                    theme::T_HERO,
                ));
                let slider_w = (ui.available_width() - 20.0).clamp(160.0, 420.0);
                ui.spacing_mut().slider_width = slider_w;
                ui.add(
                    egui::Slider::new(&mut app.draft.angle, ANGLE_RANGE)
                        .show_value(false)
                        .step_by(1.0),
                );
                ui.allocate_ui(vec2(slider_w, 16.0), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("−30°").size(theme::T_XS).color(theme::FAINT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("+30°").size(theme::T_XS).color(theme::FAINT));
                        });
                    });
                });
            });
        });
    });
}

/// Mouse outline rotated by `deg`, over a fixed crosshair.
fn preview(ui: &mut egui::Ui, deg: i8) {
    let (rect, _) = ui.allocate_exact_size(vec2(150.0, 150.0), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let guide = Stroke::new(1.0, theme::BORDER);
    p.line_segment([pos2(rect.left(), c.y), pos2(rect.right(), c.y)], guide);
    p.line_segment([pos2(c.x, rect.top()), pos2(c.x, rect.bottom())], guide);

    let (sin_a, cos_a) = (deg as f32).to_radians().sin_cos();
    let rot = |v: egui::Vec2| c + vec2(v.x * cos_a - v.y * sin_a, v.x * sin_a + v.y * cos_a);
    let (w, h) = (26.0, 46.0);
    let mut pts = Vec::with_capacity(48);
    for i in 0..48 {
        let t = i as f32 / 48.0 * std::f32::consts::TAU;
        let (s, co) = t.sin_cos();
        let x = w * co.signum() * co.abs().powf(0.6);
        let y = h * s.signum() * s.abs().powf(0.8);
        pts.push(rot(vec2(x, y)));
    }
    p.add(egui::Shape::closed_line(
        pts,
        Stroke::new(2.0, theme::ACCENT),
    ));
    p.line_segment(
        [rot(vec2(0.0, -h)), rot(vec2(0.0, -h * 0.25))],
        Stroke::new(1.5, theme::ACCENT),
    );
    p.rect_filled(
        egui::Rect::from_center_size(rot(vec2(0.0, -h * 0.6)), vec2(5.0, 10.0)),
        CornerRadius::same(2),
        theme::ACCENT,
    );
    p.text(
        rect.right_top() + vec2(-4.0, 10.0),
        Align2::RIGHT_CENTER,
        format!("{deg}°"),
        theme::mono(theme::T_XS),
        theme::MUTED,
    );
}
