//! Central theme: dark flat surfaces, hairline borders, one warm ember accent,
//! and a strict 6-step type scale so the GPU font atlas stays small and the UI
//! stays consistent across every screen.

use egui::{
    Align, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Layout, Margin, Painter, Pos2,
    Rect, Response, RichText, Sense, Stroke, TextStyle, Ui, pos2, vec2,
};

// ---------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------

/// `color` at `alpha` when the Mica backdrop is on, so the wallpaper shows
/// through; unchanged otherwise.
pub fn glass(color: Color32, on: bool, alpha: u8) -> Color32 {
    if on {
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
    } else {
        color
    }
}

pub const BG: Color32 = Color32::from_rgb(0x11, 0x13, 0x18);
pub const SIDEBAR: Color32 = Color32::from_rgb(0x0e, 0x10, 0x14);
/// Surface of cards and controls.
pub const CARD: Color32 = Color32::from_rgb(0x1a, 0x1d, 0x24);
pub const CARD_HOVER: Color32 = Color32::from_rgb(0x22, 0x27, 0x30);
pub const FIELD: Color32 = Color32::from_rgb(0x14, 0x17, 0x1d);
pub const BORDER: Color32 = Color32::from_rgb(0x2e, 0x34, 0x3f);
pub const BORDER_SOFT: Color32 = Color32::from_rgb(0x23, 0x28, 0x31);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xea, 0xed);
pub const MID: Color32 = Color32::from_rgb(0xb4, 0xba, 0xc4);
/// Secondary labels — >= 6.3:1 on CARD.
pub const MUTED: Color32 = Color32::from_rgb(0x98, 0xa0, 0xad);
/// Supporting metadata — >= 5.1:1 on CARD (WCAG AA).
pub const FAINT: Color32 = Color32::from_rgb(0x88, 0x90, 0x9e);

/// Warm ember accent matching the Scorch brand and red F7 Xtreme hardware.
pub const ACCENT: Color32 = Color32::from_rgb(0xee, 0x63, 0x52);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x2b, 0x1a, 0x19);
/// Text and glyphs drawn on the accent colour.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x11, 0x13, 0x18);

/// Status colours, kept restrained.
pub const GREEN: Color32 = Color32::from_rgb(0x6c, 0xc6, 0x7a);
pub const GREEN_DIM: Color32 = Color32::from_rgb(0x19, 0x28, 0x1d);
pub const TEAL: Color32 = Color32::from_rgb(0x8f, 0xb8, 0xcc);
pub const TEAL_DIM: Color32 = Color32::from_rgb(0x1a, 0x24, 0x2b);
pub const AMBER: Color32 = Color32::from_rgb(0xe3, 0xb3, 0x5c);
pub const AMBER_DIM: Color32 = Color32::from_rgb(0x2e, 0x26, 0x17);
pub const RED: Color32 = Color32::from_rgb(0xe8, 0x6a, 0x62);
pub const RED_DIM: Color32 = Color32::from_rgb(0x30, 0x1b, 0x1a);

// ---------------------------------------------------------------------------
// Strict 6-step type scale (minimises GPU glyph atlas size)
// ---------------------------------------------------------------------------

pub const T_XS: f32 = 11.0;
pub const T_SM: f32 = 12.0;
pub const T_BODY: f32 = 13.5;
pub const T_SUB: f32 = 16.0;
pub const T_HEAD: f32 = 22.0;
pub const T_HERO: f32 = 32.0;

/// Corner radii.
const R_CARD: u8 = 10;
const R_CONTROL: u8 = 6;

pub const INTER: &[u8] = include_bytes!("../assets/Inter.ttf");

/// Top view of the VortexSeries IGNIX Xtreme F7 Extreme, compressed PNG.
const MOUSE_PHOTO_PNG: &[u8] = include_bytes!("../assets/f7_xtreme.png");
pub const MOUSE_PHOTO_SIZE: [usize; 2] = [294, 520];

/// App logo, 64 px straight RGBA (reused for both window icon and sidebar/about).
pub const LOGO_64: &[u8] = include_bytes!("../assets/scorch_64.rgba");
const LOGO_SIZE: [usize; 2] = [64, 64];

// ---------------------------------------------------------------------------
// Typography
// ---------------------------------------------------------------------------

/// Font for technical figures: DPI, Hz, ms, percentages.
pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

/// A technical value at one of the type-scale sizes.
pub fn figure(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text.into()).font(mono(size)).color(TEXT)
}

// ---------------------------------------------------------------------------
// Global style
// ---------------------------------------------------------------------------

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        "inter".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(INTER)),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .push("inter".to_owned());

    let mono_family = fonts.families.entry(FontFamily::Monospace).or_default();
    if let Some(mono_bytes) = load_system_monospace() {
        fonts.font_data.insert(
            "sys_mono".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(mono_bytes)),
        );
        mono_family.push("sys_mono".to_owned());
    }
    // Inter stays as fallback so typographic symbols (−, ·, °, ×) always render.
    mono_family.push("inter".to_owned());
    ctx.set_fonts(fonts);

    let mut style = (*ctx.global_style()).clone();
    style.visuals = egui::Visuals::dark();
    let v = &mut style.visuals;
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.faint_bg_color = CARD;
    v.extreme_bg_color = FIELD;
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0xee, 0x63, 0x52, 60);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = ACCENT;
    v.warn_fg_color = AMBER;
    v.error_fg_color = RED;
    v.window_stroke = Stroke::new(1.0, BORDER);
    v.window_corner_radius = CornerRadius::same(R_CARD);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(70),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 10,
        spread: 0,
        color: Color32::from_black_alpha(60),
    };
    v.slider_trailing_fill = true;

    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(R_CONTROL);
        w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.weak_bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SOFT);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);

    v.widgets.inactive.bg_fill = BORDER;
    v.widgets.inactive.weak_bg_fill = FIELD;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, MID);

    v.widgets.hovered.bg_fill = Color32::from_rgb(0x3a, 0x41, 0x4d);
    v.widgets.hovered.weak_bg_fill = CARD_HOVER;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x44, 0x4c, 0x58));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);

    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = CARD_HOVER;
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);

    v.widgets.open.weak_bg_fill = CARD_HOVER;
    v.widgets.open.bg_stroke = Stroke::new(1.0, ACCENT);

    style.spacing.item_spacing = vec2(8.0, 8.0);
    style.spacing.button_padding = vec2(12.0, 6.0);
    style.spacing.interact_size.y = 28.0;
    style.spacing.slider_width = 190.0;
    style.spacing.slider_rail_height = 4.0;
    style.spacing.combo_width = 170.0;
    style.spacing.menu_margin = Margin::same(6);
    style.spacing.window_margin = Margin::same(16);
    style.animation_time = 0.12;

    style.text_styles = [
        (TextStyle::Heading, FontId::proportional(T_HEAD)),
        (TextStyle::Body, FontId::proportional(T_BODY)),
        (TextStyle::Button, FontId::proportional(T_BODY)),
        (TextStyle::Small, FontId::proportional(T_XS)),
        (TextStyle::Monospace, FontId::monospace(T_SM)),
    ]
    .into();

    ctx.set_global_style(style);
}

// ---------------------------------------------------------------------------
// Building blocks
// ---------------------------------------------------------------------------

/// The one container: flat surface, hairline border.
pub fn card() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER_SOFT))
        .corner_radius(CornerRadius::same(R_CARD))
        .inner_margin(Margin::same(20))
}

/// Section label: small uppercase, letter-spaced.
pub fn section(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .size(T_XS)
            .color(MUTED)
            .extra_letter_spacing(1.0),
    );
}

/// Small outlined tag for actionable/abnormal states only.
pub fn badge(ui: &mut Ui, text: &str, fg: Color32, _bg: Color32) {
    Frame::new()
        .stroke(Stroke::new(1.0, fg.gamma_multiply(0.55)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text.to_uppercase())
                    .size(T_XS)
                    .color(fg)
                    .extra_letter_spacing(0.6),
            );
        });
}

pub fn dot(ui: &mut Ui, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui.painter().circle_filled(rect.center(), size * 0.5, color);
}

/// Filled accent button: the main action on a screen.
pub fn primary(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.into())
            .size(T_BODY)
            .color(ON_ACCENT)
            .strong(),
    )
    .fill(ACCENT)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(R_CONTROL))
    .min_size(vec2(0.0, 32.0))
}

/// Outlined secondary button.
pub fn ghost(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).size(T_SM).color(TEXT))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(R_CONTROL))
        .min_size(vec2(0.0, 32.0))
}

pub fn ghost_small(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).size(T_SM).color(MID))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(R_CONTROL))
        .min_size(vec2(0.0, 26.0))
}

pub fn danger(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.into()).size(T_SM).color(RED))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, RED.gamma_multiply(0.5)))
        .corner_radius(CornerRadius::same(R_CONTROL))
        .min_size(vec2(0.0, 32.0))
}

/// One option of a segmented choice.
pub fn segment(ui: &mut Ui, text: &str, selected: bool, width: f32) -> Response {
    let size = vec2(width, 32.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(response.id, response.hovered(), 0.1);
    let painter = ui.painter();
    let (fill, stroke, color) = if selected {
        (ACCENT_SOFT, ACCENT, ACCENT)
    } else {
        (
            FIELD.lerp_to_gamma(CARD_HOVER, hover),
            BORDER_SOFT.lerp_to_gamma(BORDER, hover),
            MID.lerp_to_gamma(TEXT, hover),
        )
    };
    painter.rect(
        rect,
        CornerRadius::same(R_CONTROL),
        fill,
        Stroke::new(1.0, stroke),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        mono(T_SM),
        color,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Clean page header: title on the left, contextual actions on the right.
pub fn page_header(ui: &mut Ui, title: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(T_HEAD).color(TEXT).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            right(ui);
        });
    });
    ui.add_space(16.0);
}

/// Label, big figure, and a note under it.
pub fn metric(ui: &mut Ui, label: &str, value: &str, unit: &str, note: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        section(ui, label);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(figure(value, T_HERO));
            if !unit.is_empty() {
                ui.label(RichText::new(unit).size(T_SM).color(MUTED));
            }
        });
        if !note.is_empty() {
            ui.label(RichText::new(note).size(T_XS).color(MUTED));
        }
    });
}

#[derive(Clone, Copy)]
pub enum Icon {
    Overview,
    Dpi,
    Buttons,
    Advanced,
    Macros,
    Settings,
    About,
}

/// Line icons painted into a 16x16 box, one stroke weight throughout.
pub fn paint_icon(painter: &Painter, center: Pos2, icon: Icon, color: Color32) {
    let s = Stroke::new(1.4, color);
    match icon {
        Icon::Overview => {
            for (dx, dy) in [(-3.5, -3.5), (3.5, -3.5), (-3.5, 3.5), (3.5, 3.5)] {
                painter.rect_stroke(
                    Rect::from_center_size(center + vec2(dx, dy), vec2(5.5, 5.5)),
                    CornerRadius::same(1),
                    s,
                    egui::StrokeKind::Middle,
                );
            }
        }
        Icon::Dpi => {
            painter.circle_stroke(center, 6.0, s);
            painter.circle_filled(center, 1.6, color);
            for d in [
                vec2(0.0, -1.0),
                vec2(0.0, 1.0),
                vec2(-1.0, 0.0),
                vec2(1.0, 0.0),
            ] {
                painter.line_segment([center + d * 3.6, center + d * 8.4], s);
            }
        }
        Icon::Buttons => {
            let body = Rect::from_center_size(center, vec2(10.0, 15.0));
            painter.rect_stroke(body, CornerRadius::same(5), s, egui::StrokeKind::Middle);
            painter.line_segment([body.center_top(), center], s);
            painter.line_segment(
                [pos2(body.left(), center.y), pos2(body.right(), center.y)],
                s,
            );
        }
        Icon::Advanced => {
            for (i, knob) in [-3.0f32, 3.0, -1.0].iter().enumerate() {
                let y = center.y - 5.0 + i as f32 * 5.0;
                painter.line_segment([pos2(center.x - 7.0, y), pos2(center.x + 7.0, y)], s);
                painter.circle_filled(pos2(center.x + knob, y), 2.0, color);
            }
        }
        Icon::Macros => {
            for (i, w) in [10.0, 14.0, 8.0].iter().enumerate() {
                let y = center.y - 5.0 + i as f32 * 5.0;
                painter.line_segment([pos2(center.x - 7.0, y), pos2(center.x - 7.0 + w, y)], s);
            }
        }
        Icon::Settings => {
            painter.circle_stroke(center, 3.0, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                painter.line_segment(
                    [center + d * 5.0, center + d * 7.2],
                    Stroke::new(1.8, color),
                );
            }
        }
        Icon::About => {
            painter.circle_stroke(center, 6.8, s);
            painter.circle_filled(center + vec2(0.0, -3.0), 1.0, color);
            painter.line_segment([center + vec2(0.0, -0.6), center + vec2(0.0, 3.8)], s);
        }
    }
}

/// Sidebar entry: monochrome icon and label; the selected one gets a
/// raised surface and an accent icon.
pub fn nav_item(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    selected: bool,
    badge: Option<usize>,
) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(response.id, response.hovered(), 0.1);
    let painter = ui.painter();
    if selected {
        painter.rect(
            rect,
            CornerRadius::same(R_CONTROL),
            ACCENT_SOFT,
            Stroke::new(1.0, ACCENT.gamma_multiply(0.45)),
            egui::StrokeKind::Inside,
        );
    } else if hover > 0.0 {
        painter.rect_filled(
            rect,
            CornerRadius::same(R_CONTROL),
            CARD.gamma_multiply(hover * 0.7),
        );
    }
    paint_icon(
        painter,
        pos2(rect.left() + 18.0, rect.center().y),
        icon,
        if selected {
            ACCENT
        } else {
            MUTED.lerp_to_gamma(TEXT, hover)
        },
    );
    painter.text(
        pos2(rect.left() + 36.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(T_BODY),
        if selected {
            TEXT
        } else {
            MID.lerp_to_gamma(TEXT, hover)
        },
    );
    if let Some(n) = badge {
        painter.text(
            pos2(rect.right() - 12.0, rect.center().y),
            Align2::RIGHT_CENTER,
            n.to_string(),
            mono(T_XS),
            FAINT,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Bar chart of the DPI stages. Always clickable; returns the clicked stage.
pub fn stage_strip(
    ui: &mut Ui,
    stages: &[(u32, [u8; 3])],
    active: usize,
    selected: Option<usize>,
    height: f32,
) -> Option<usize> {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    if stages.is_empty() {
        return None;
    }
    let n = stages.len() as f32;
    let gap = 8.0;
    let bar_w = ((width - gap * (n - 1.0)) / n).min(120.0);
    let total = bar_w * n + gap * (n - 1.0);
    let left = rect.left() + (width - total) / 2.0;
    let max = stages.iter().map(|s| s.0).max().unwrap_or(1).max(100) as f32;
    let label_h = 38.0;
    let plot_h = rect.height() - label_h;
    let mut clicked = None;
    for (i, &(dpi, rgb)) in stages.iter().enumerate() {
        let x = left + i as f32 * (bar_w + gap);
        let frac = ((dpi.max(50) as f32).ln() - 50f32.ln()) / (max.ln() - 50f32.ln()).max(0.01);
        let h = 10.0 + (plot_h - 10.0) * frac.clamp(0.0, 1.0);
        let bar = Rect::from_min_size(pos2(x, rect.top() + plot_h - h), vec2(bar_w, h));
        let hit = Rect::from_min_max(pos2(x, rect.top()), pos2(x + bar_w, rect.bottom()));
        let resp = ui.interact(hit, ui.make_persistent_id(("stage", i)), Sense::click());
        let hover = ui
            .ctx()
            .animate_bool_with_time(resp.id, resp.hovered(), 0.1);
        let is_active = i == active;
        let is_selected = selected == Some(i);
        let stage_color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        let painter = ui.painter();
        let fill = if is_selected || (selected.is_none() && is_active) {
            CARD_HOVER.lerp_to_gamma(BORDER, 0.5)
        } else {
            FIELD.lerp_to_gamma(CARD_HOVER, hover)
        };
        painter.rect(
            bar,
            CornerRadius::same(4),
            fill,
            Stroke::new(1.0, if is_selected { ACCENT } else { BORDER_SOFT }),
            egui::StrokeKind::Inside,
        );
        // Stage colour as a thin cap.
        painter.rect_filled(
            Rect::from_min_size(bar.min + vec2(3.0, 3.0), vec2(bar_w - 6.0, 3.0)),
            CornerRadius::same(1),
            stage_color,
        );
        painter.text(
            pos2(x + bar_w / 2.0, rect.top() + plot_h + 12.0),
            Align2::CENTER_CENTER,
            dpi.to_string(),
            mono(T_BODY),
            if is_active || is_selected { TEXT } else { MID },
        );
        painter.text(
            pos2(x + bar_w / 2.0, rect.top() + plot_h + 29.0),
            Align2::CENTER_CENTER,
            if is_active {
                "ACTIVE".to_owned()
            } else {
                format!("STAGE {}", i + 1)
            },
            mono(T_XS),
            if is_active { ACCENT } else { FAINT },
        );
        if resp.clicked() {
            clicked = Some(i);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    clicked
}

/// Switch. `on` is flipped on click.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let size = vec2(36.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(response.id, *on, 0.12);
    let hover = response.hovered();
    let painter = ui.painter();
    let off_track = if hover { CARD_HOVER } else { FIELD };
    painter.rect(
        rect,
        CornerRadius::same(10),
        off_track.lerp_to_gamma(ACCENT, t),
        Stroke::new(1.0, BORDER.lerp_to_gamma(ACCENT, t)),
        egui::StrokeKind::Inside,
    );
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
    painter.circle_filled(
        pos2(x, rect.center().y),
        6.5,
        MUTED.lerp_to_gamma(ON_ACCENT, t),
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A setting: title and help text on the left, its control on the right.
pub fn setting_row(ui: &mut Ui, title: &str, help: &str, control: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let text_w = (ui.available_width() - 200.0).max(160.0);
        ui.vertical(|ui| {
            ui.set_width(text_w);
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(title).size(T_BODY).color(TEXT));
            if !help.is_empty() {
                ui.label(RichText::new(help).size(T_XS).color(MUTED));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
    ui.add_space(8.0);
}

/// A dropdown over `(label, value)` options. Returns true when it changed.
pub fn choice<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: &str,
    value: &mut T,
    options: &[(&str, T)],
    width: f32,
) -> bool {
    let current = options
        .iter()
        .find(|(_, v)| v == value)
        .map(|(l, _)| (*l).to_owned())
        .unwrap_or_else(|| "Custom".to_owned());
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(current)
        .width(width)
        .show_ui(ui, |ui| {
            for (label, v) in options {
                if ui.selectable_label(*value == *v, *label).clicked() && *value != *v {
                    *value = *v;
                    changed = true;
                }
            }
        });
    changed
}

/// Selection marker shared by list rows: subtle tinted surface and full border.
fn row_background(painter: &Painter, rect: Rect, selected: bool, hover: f32) {
    if selected {
        painter.rect(
            rect,
            CornerRadius::same(R_CONTROL),
            CARD_HOVER.lerp_to_gamma(ACCENT_SOFT, 0.35),
            Stroke::new(1.0, ACCENT.gamma_multiply(0.7)),
            egui::StrokeKind::Inside,
        );
    } else if hover > 0.0 {
        painter.rect_filled(
            rect,
            CornerRadius::same(R_CONTROL),
            CARD_HOVER.gamma_multiply(hover * 0.8),
        );
    }
}

pub fn macro_row(ui: &mut Ui, name: &str, steps: usize, kind: &str, selected: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 54.0), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(response.id, response.hovered(), 0.1);
    let painter = ui.painter().with_clip_rect(rect.shrink2(vec2(0.0, 1.0)));
    row_background(&painter, rect, selected, hover);
    let icon = Rect::from_min_size(rect.min + vec2(12.0, 12.0), vec2(30.0, 30.0));
    painter.rect(
        icon,
        CornerRadius::same(R_CONTROL),
        FIELD,
        Stroke::new(1.0, if selected { ACCENT } else { BORDER }),
        egui::StrokeKind::Inside,
    );
    let initial = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "M".to_owned());
    painter.text(
        icon.center(),
        Align2::CENTER_CENTER,
        initial,
        mono(T_BODY),
        if selected { ACCENT } else { MID },
    );
    painter.text(
        pos2(rect.left() + 54.0, rect.top() + 18.0),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(T_BODY),
        if selected { TEXT } else { MID },
    );
    painter.text(
        pos2(rect.left() + 54.0, rect.top() + 36.0),
        Align2::LEFT_CENTER,
        format!("{steps} steps · {kind}"),
        mono(T_XS),
        FAINT,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn step_row(
    ui: &mut Ui,
    index: usize,
    is_delay: bool,
    action: &str,
    detail: &str,
    time: &str,
    selected: bool,
) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 48.0), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(response.id, response.hovered(), 0.1);
    let painter = ui.painter().with_clip_rect(rect.shrink(1.0));
    row_background(&painter, rect, selected, hover);

    painter.text(
        pos2(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("{:02}", index + 1),
        mono(T_XS),
        FAINT,
    );

    let (badge_text, badge_fg) = if is_delay {
        ("DLY", AMBER)
    } else {
        ("KEY", ACCENT)
    };
    let badge = Rect::from_center_size(pos2(rect.left() + 62.0, rect.center().y), vec2(36.0, 20.0));
    painter.rect_stroke(
        badge,
        CornerRadius::same(4),
        Stroke::new(1.0, badge_fg.gamma_multiply(0.5)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        badge.center(),
        Align2::CENTER_CENTER,
        badge_text,
        mono(T_XS),
        badge_fg,
    );

    painter.text(
        pos2(rect.left() + 92.0, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        action,
        FontId::proportional(T_BODY),
        if selected { TEXT } else { MID },
    );
    painter.text(
        pos2(rect.left() + 92.0, rect.top() + 33.0),
        Align2::LEFT_CENTER,
        detail,
        mono(T_XS),
        FAINT,
    );
    painter.text(
        pos2(rect.right() - 12.0, rect.center().y),
        Align2::RIGHT_CENTER,
        time,
        mono(T_SM),
        MUTED,
    );

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Horizontal battery gauge, segmented like a hardware readout.
pub fn battery_bar(ui: &mut Ui, percent: u8, width: f32) {
    let segments = 10;
    let gap = 2.0;
    let seg_w = (width - gap * (segments - 1) as f32) / segments as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let lit = ((percent.min(100) as f32 / 10.0).ceil() as usize).min(segments);
    let color = if percent <= 20 { RED } else { GREEN };
    for i in 0..segments {
        let r = Rect::from_min_size(
            pos2(rect.left() + i as f32 * (seg_w + gap), rect.top()),
            vec2(seg_w, rect.height()),
        );
        ui.painter().rect_filled(
            r,
            CornerRadius::same(1),
            if i < lit { color } else { BORDER_SOFT },
        );
    }
}

pub fn key_value(ui: &mut Ui, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(T_SM).color(MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).font(mono(T_SM)).color(TEXT));
        });
    });
}

pub fn human_ms(ms: u64) -> String {
    if ms < 1000 {
        format!("{ms} ms")
    } else {
        format!("{:.2} s", ms as f64 / 1000.0)
    }
}

pub fn hairline(ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0, BORDER_SOFT);
}

// ---------------------------------------------------------------------------
// Images
// ---------------------------------------------------------------------------

/// Upload an embedded RGBA image once and keep it in egui's memory.
fn cached_texture(
    ctx: &egui::Context,
    name: &'static str,
    size: [usize; 2],
    rgba: &[u8],
) -> egui::TextureHandle {
    let id = egui::Id::unique(name);
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return tex;
    }
    let image = egui::ColorImage::from_rgba_unmultiplied(size, rgba);
    let tex = ctx.load_texture(name, image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

/// Decode an embedded RGBA PNG once and keep its texture in egui's memory.
fn cached_png_texture(
    ctx: &egui::Context,
    name: &'static str,
    png_bytes: &[u8],
) -> egui::TextureHandle {
    let id = egui::Id::unique(name);
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return tex;
    }
    let decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let image = match decoder.read_info() {
        Ok(mut reader) => {
            let mut buf = vec![0; reader.output_buffer_size().unwrap_or(0)];
            match reader.next_frame(&mut buf) {
                Ok(info) => egui::ColorImage::from_rgba_unmultiplied(
                    [info.width as usize, info.height as usize],
                    &buf[..info.buffer_size()],
                ),
                Err(_) => egui::ColorImage::new([1, 1], vec![Color32::TRANSPARENT]),
            }
        }
        Err(_) => egui::ColorImage::new([1, 1], vec![Color32::TRANSPARENT]),
    };
    let tex = ctx.load_texture(name, image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

fn paint_image(ui: &Ui, tex: &egui::TextureHandle, rect: Rect, tint: Color32) {
    ui.painter().image(
        tex.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        tint,
    );
}

/// Draws the mouse photo `height` points tall and returns where it went.
/// `dim` greys it out (mouse offline).
pub fn mouse_photo(ui: &mut Ui, height: f32, dim: bool) -> Rect {
    let [w, h] = MOUSE_PHOTO_SIZE;
    let size = vec2(height * w as f32 / h as f32, height);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let tex = cached_png_texture(ui.ctx(), "f7_xtreme_photo", MOUSE_PHOTO_PNG);
    let tint = if dim {
        Color32::from_white_alpha(90)
    } else {
        Color32::WHITE
    };
    paint_image(ui, &tex, rect, tint);
    rect
}

/// Load a genuine Windows monospace font at runtime for tabular technical
/// figures without adding embedded font bloat. Falls back to Inter if absent.
fn load_system_monospace() -> Option<Vec<u8>> {
    #[cfg(windows)]
    {
        let root = std::env::var_os("SystemRoot")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
        let fonts_dir = root.join("Fonts");
        for name in ["CascadiaMono.ttf", "consola.ttf", "lucon.ttf"] {
            if let Ok(bytes) = std::fs::read(fonts_dir.join(name)) {
                return Some(bytes);
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// The Scorch logo, `size` points square.
pub fn logo(ui: &mut Ui, size: f32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let tex = cached_texture(ui.ctx(), "scorch_logo", LOGO_SIZE, LOGO_64);
    paint_image(ui, &tex, rect, Color32::WHITE);
    rect
}
