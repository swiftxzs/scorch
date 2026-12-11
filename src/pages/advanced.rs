//! Power and tracking options that don't belong to a DPI stage.

use eframe::egui::{self, Align2, CornerRadius, RichText, Sense, Stroke, pos2, vec2};

use crate::app::IgnixApp;
use crate::mouse::{ANGLE_RANGE, SLEEP_TIMES};
use crate::pages::device::{header_actions, waiting_for_mouse};
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(
        ui,
        "Power & Advanced",
        "Sleep, wireless range, sensor frame rate and tracking angle",
        |ui| header_actions(app, ui),
    );
    if waiting_for_mouse(app, ui) {
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section(ui, "Power & wireless");
                ui.add_space(8.0);
                theme::setting_row(
                    ui,
                    "Mouse sleep time",
                    "After this long without movement the mouse sleeps and its lights turn off.",
                    |ui| {
                        theme::choice(ui, "sleep_time", &mut app.draft.sleep_time, &SLEEP_TIMES, 90.0);
                    },
                );
                theme::setting_row(
                    ui,
                    "Long distance mode",
                    "Stronger signal and interference resistance at range. Shortens battery life.",
                    |ui| {
                        theme::toggle(ui, &mut app.draft.long_range);
                    },
                );
            });
            ui.add_space(12.0);
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::section(ui, "Sensor");
                ui.add_space(8.0);
                theme::setting_row(
                    ui,
                    "20K FPS scanning",
                    "Sensor reads 20,000 frames per second. Smoother at speed, shorter battery life.",
                    |ui| {
                        theme::toggle(ui, &mut app.draft.fps_20k);
                    },
                );
            });
            ui.add_space(12.0);
            angle(app, ui);
            ui.add_space(18.0);
        });
}

fn angle(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::section(ui, "Mouse angle");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if app.draft.angle != 0 && ui.add(theme::ghost_small("Reset to 0°")).clicked() {
                    app.draft.angle = 0;
                }
            });
        });
        ui.label(
            RichText::new(
                "If you hold the mouse at a tilt, set the same angle here so a sideways swipe still moves the cursor straight across.",
            )
            .size(11.0)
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
                    34.0,
                ));
                ui.spacing_mut().slider_width = (ui.available_width() - 20.0).clamp(160.0, 420.0);
                ui.add(
                    egui::Slider::new(&mut app.draft.angle, ANGLE_RANGE)
                        .show_value(false)
                        .step_by(1.0),
                );
                ui.horizontal(|ui| {
                    ui.label(RichText::new("−30°").font(theme::mono(10.5)).color(theme::FAINT));
                    ui.add_space(ui.spacing().slider_width - 60.0);
                    ui.label(RichText::new("+30°").font(theme::mono(10.5)).color(theme::FAINT));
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

    // Rounded mouse outline as a polygon so it can rotate.
    let a = (deg as f32).to_radians();
    let rot =
        |v: egui::Vec2| c + vec2(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos());
    let (w, h) = (26.0, 46.0);
    let mut pts = Vec::new();
    for i in 0..48 {
        let t = i as f32 / 48.0 * std::f32::consts::TAU;
        // Superellipse: flat sides, round ends.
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
        theme::mono(11.0),
        theme::MUTED,
    );
}
