use eframe::egui::{
    self, Align, Align2, FontFamily, Layout, RichText, ScrollArea, Sense, pos2, vec2,
};

use crate::app::IgnixApp;
use crate::keys::{self, KeyGroup};
use crate::macros::HeaderMode;
use crate::macros::model::MAX_STEPS;
use crate::theme;

pub fn show(app: &mut IgnixApp, ui: &mut egui::Ui) {
    header(app, ui);

    if app.store.macros.is_empty() {
        empty_state(app, ui);
        return;
    }

    if app.editor.selected_macro >= app.store.macros.len() {
        app.editor.selected_macro = app.store.macros.len() - 1;
    }
    if let Some(selected) = app.editor.selected_step {
        let len = app.store.macros[app.editor.selected_macro].steps.len();
        if selected >= len {
            app.editor.selected_step = len.checked_sub(1);
        }
    }

    let body_h = ui.available_height();
    let total = ui.available_width();
    let (left, right) = if total < 860.0 {
        (190.0, 250.0)
    } else {
        (232.0, 308.0)
    };
    let center = (total - left - right - 24.0).max(220.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(vec2(left, body_h), Layout::top_down(Align::Min), |ui| {
            macro_list(app, ui);
        });
        ui.add_space(12.0);
        ui.allocate_ui_with_layout(vec2(center, body_h), Layout::top_down(Align::Min), |ui| {
            step_list(app, ui);
        });
        ui.add_space(12.0);
        ui.allocate_ui_with_layout(vec2(right, body_h), Layout::top_down(Align::Min), |ui| {
            inspector(app, ui, body_h, right);
        });
    });
}

fn header(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(ui, "Macros", |ui| {
        if ui.add(theme::ghost("Import .ini")).clicked() {
            app.import_ini();
        }
        if ui.add(theme::ghost("Import Compx")).clicked() {
            app.import_compx();
        }
        if app.editor.dirty {
            theme::badge(ui, "UNSAVED", theme::AMBER, theme::AMBER_DIM);
            if ui.add(theme::primary("Save macro")).clicked() {
                app.save_current(true);
            }
        }
    });
}

fn empty_state(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let height = ui.available_height().max(320.0);
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), height),
        Layout::top_down(Align::Center),
        |ui| {
            ui.add_space(80.0);
            theme::card().show(ui, |ui| {
                ui.set_width(420.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("No macros yet")
                            .size(theme::T_HEAD)
                            .color(theme::TEXT),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "Create a new macro or import an .ini or Compx file to get started.",
                        )
                        .size(theme::T_SM)
                        .color(theme::MUTED),
                    );
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui.add(theme::primary("New macro")).clicked() {
                            app.new_macro();
                        }
                        if ui.add(theme::ghost("Import .ini")).clicked() {
                            app.import_ini();
                        }
                        if ui.add(theme::ghost("Import Compx")).clicked() {
                            app.import_compx();
                        }
                    });
                });
            });
        },
    );
}

// ---------------------------------------------------------------------------
// Left column
// ---------------------------------------------------------------------------

fn macro_list(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let mut clicked = None;
    let mut create = false;
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_height(ui.available_height());
        ui.horizontal(|ui| {
            theme::section(ui, "Library");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(app.store.macros.len().to_string())
                        .size(theme::T_XS)
                        .color(theme::MUTED),
                );
            });
        });
        ui.add_space(6.0);
        let width = ui.available_width();
        if ui
            .add_sized([width, 32.0], theme::primary("+ New macro"))
            .clicked()
        {
            create = true;
        }
        ui.add_space(8.0);
        let list_h = ui.available_height().max(80.0);
        ScrollArea::vertical()
            .id_salt("macro_list")
            .max_height(list_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for index in 0..app.store.macros.len() {
                    let selected = index == app.editor.selected_macro;
                    let (name, steps, kind) = {
                        let macro_doc = &app.store.macros[index];
                        (
                            macro_doc.name.as_str(),
                            macro_doc.steps.len(),
                            macro_doc.header.label(),
                        )
                    };
                    if theme::macro_row(ui, name, steps, kind, selected).clicked() {
                        clicked = Some(index);
                    }
                    ui.add_space(4.0);
                }
            });
    });
    if create {
        app.new_macro();
    }
    if let Some(index) = clicked {
        app.select_macro(index);
    }
}

// ---------------------------------------------------------------------------
// Centre column
// ---------------------------------------------------------------------------

fn step_list(app: &mut IgnixApp, ui: &mut egui::Ui) {
    let macro_index = app.editor.selected_macro;
    let mut select_step = None;

    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_height(ui.available_height());
        let name = app
            .store
            .macros
            .get(macro_index)
            .map(|m| m.name.clone())
            .unwrap_or_default();
        let step_count = app
            .store
            .macros
            .get(macro_index)
            .map(|m| m.steps.len())
            .unwrap_or(0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                theme::section(ui, "Sequence");
                ui.label(
                    RichText::new(&name)
                        .size(theme::T_BODY)
                        .color(theme::TEXT)
                        .strong(),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{step_count} steps"))
                        .size(theme::T_XS)
                        .color(theme::MUTED),
                );
            });
        });
        ui.add_space(6.0);

        let has_step = app.editor.selected_step.is_some();
        let selected = app.editor.selected_step.unwrap_or(0);
        let can_add = step_count < MAX_STEPS;
        let can_up = has_step && selected > 0;
        let can_down = has_step && selected + 1 < step_count;

        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(can_add, theme::ghost_small("+ Delay"))
                .on_disabled_hover_text(format!("Maximum of {MAX_STEPS} steps reached."))
                .clicked()
            {
                app.add_delay();
            }
            if ui
                .add_enabled(can_add, theme::ghost_small("+ Key"))
                .on_disabled_hover_text(format!("Maximum of {MAX_STEPS} steps reached."))
                .clicked()
            {
                app.add_key();
            }
            if ui
                .add_enabled(has_step && can_add, theme::ghost_small("Duplicate"))
                .clicked()
            {
                app.duplicate_step();
            }
            if ui.add_enabled(can_up, theme::ghost_small("Up")).clicked() {
                app.move_step(true);
            }
            if ui
                .add_enabled(can_down, theme::ghost_small("Down"))
                .clicked()
            {
                app.move_step(false);
            }
            if ui
                .add_enabled(has_step, theme::ghost_small("Delete"))
                .clicked()
            {
                app.delete_step();
            }
        });
        ui.add_space(6.0);
        table_header(ui);
        ui.add_space(2.0);

        let list_h = (ui.available_height() - 28.0).max(80.0);
        let selected_step = app.editor.selected_step;
        if step_count == 0 {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), list_h),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.add_space(40.0);
                    ui.label(
                        RichText::new("No steps yet")
                            .size(theme::T_BODY)
                            .color(theme::MUTED),
                    );
                    ui.label(
                        RichText::new("Add a delay or a key press to build the sequence.")
                            .size(theme::T_XS)
                            .color(theme::FAINT),
                    );
                },
            );
        } else {
            // Set item_spacing.y BEFORE show_rows so virtualized row stride matches
            // the rendered row spacing accurately across large macros.
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ScrollArea::vertical()
                    .id_salt("step_list")
                    .max_height(list_h)
                    .auto_shrink([false, false])
                    .show_rows(ui, 48.0, step_count, |ui, row_range| {
                        if let Some(mac) = app.store.macros.get(macro_index) {
                            for index in row_range {
                                let Some(step) = mac.steps.get(index) else {
                                    continue;
                                };
                                let is_selected = selected_step == Some(index);
                                let action = step.action();
                                let detail = step.detail();
                                let time = step.time_label();
                                if theme::step_row(
                                    ui,
                                    index,
                                    step.is_delay(),
                                    &action,
                                    &detail,
                                    &time,
                                    is_selected,
                                )
                                .clicked()
                                {
                                    select_step = Some(index);
                                }
                            }
                        }
                    });
            });
        }

        ui.add_space(4.0);
        theme::hairline(ui);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if let Some(mac) = app.store.macros.get(macro_index) {
                let total_all: u64 = mac.steps.iter().map(|s| s.hold_ms as u64).sum();
                ui.label(
                    RichText::new(format!(
                        "{} delays · {} total",
                        theme::human_ms(mac.total_ms()),
                        theme::human_ms(total_all)
                    ))
                    .size(theme::T_XS)
                    .color(theme::MUTED),
                );
            }
        });
    });

    if let Some(index) = select_step {
        app.select_step(index);
    }
}

fn table_header(ui: &mut egui::Ui) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 18.0), Sense::hover());
    let painter = ui.painter();
    let y = rect.center().y;
    painter.text(
        pos2(rect.left() + 14.0, y),
        Align2::LEFT_CENTER,
        "#",
        theme::mono(theme::T_XS),
        theme::FAINT,
    );
    painter.text(
        pos2(rect.left() + 54.0, y),
        Align2::LEFT_CENTER,
        "TYPE",
        theme::mono(theme::T_XS),
        theme::FAINT,
    );
    painter.text(
        pos2(rect.left() + 92.0, y),
        Align2::LEFT_CENTER,
        "ACTION",
        theme::mono(theme::T_XS),
        theme::FAINT,
    );
    painter.text(
        pos2(rect.right() - 12.0, y),
        Align2::RIGHT_CENTER,
        "TIME",
        theme::mono(theme::T_XS),
        theme::FAINT,
    );
}

// ---------------------------------------------------------------------------
// Right column
// ---------------------------------------------------------------------------

fn inspector(app: &mut IgnixApp, ui: &mut egui::Ui, body_h: f32, col_w: f32) {
    let macro_index = app.editor.selected_macro;
    // Reserve exact room for the "Export & manage" card so it stays on-screen
    // even at the minimum window height; the properties card scrolls internally.
    let actions_h = if col_w < 280.0 { 196.0 } else { 184.0 };
    let props_h = (body_h - actions_h - 10.0).max(120.0);

    let mut rename_clicked = false;
    let mut export_ini = false;
    let mut export_compx = false;
    let mut delete_macro = false;
    let mut save_clicked = false;

    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), props_h),
        Layout::top_down(Align::Min),
        |ui| {
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(ui.available_height());
                let Some(mac) = app.store.macros.get_mut(macro_index) else {
                    return;
                };
                let editor = &mut app.editor;

                ScrollArea::vertical()
                    .id_salt("inspector")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        theme::section(ui, "Name");
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut editor.rename_buf)
                                    .desired_width((ui.available_width() - 78.0).max(80.0))
                                    .hint_text("Macro name"),
                            );
                            if response.lost_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Enter))
                            {
                                rename_clicked = true;
                            }
                            if ui.add(theme::ghost_small("Rename")).clicked() {
                                rename_clicked = true;
                            }
                        });

                        ui.add_space(14.0);
                        theme::section(ui, "Playback mode");
                        ui.add_space(4.0);
                        let gap = 6.0;
                        let seg_w = ((ui.available_width() - gap) / 2.0).max(70.0);
                        for pair in [
                            [HeaderMode::Default, HeaderMode::Toggle],
                            [HeaderMode::Hold, HeaderMode::Repeat],
                        ] {
                            ui.horizontal(|ui| {
                                for mode in pair {
                                    let selected = mac.header == mode;
                                    if theme::segment(ui, mode.label(), selected, seg_w).clicked() {
                                        mac.header = mode;
                                        editor.dirty = true;
                                    }
                                }
                            });
                        }
                        if mac.header == HeaderMode::Repeat {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Repeats")
                                        .size(theme::T_SM)
                                        .color(theme::MUTED),
                                );
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut mac.repeat)
                                            .range(1..=250)
                                            .speed(1.0),
                                    )
                                    .changed()
                                {
                                    editor.dirty = true;
                                }
                            });
                        }
                        ui.label(
                            RichText::new(mac.header.hint())
                                .size(theme::T_XS)
                                .color(theme::FAINT),
                        );

                        ui.add_space(14.0);
                        theme::hairline(ui);
                        ui.add_space(12.0);

                        let step_count = mac.steps.len();
                        if let Some(selected) = editor
                            .selected_step
                            .filter(|selected| *selected < step_count)
                        {
                            let step = &mut mac.steps[selected];
                            theme::section(ui, "Selected step");
                            ui.add_space(6.0);

                            if step.is_delay() {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Duration")
                                            .size(theme::T_SM)
                                            .color(theme::MUTED),
                                    );
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut step.hold_ms)
                                                .range(1..=600_000)
                                                .speed(5.0)
                                                .suffix(" ms"),
                                        )
                                        .changed()
                                    {
                                        editor.dirty = true;
                                    }
                                });
                            } else {
                                let old_key = step.key.clone();
                                egui::ComboBox::from_id_salt("macro_key_picker")
                                    .width(ui.available_width() - 8.0)
                                    .selected_text(
                                        RichText::new(if step.key.is_empty() {
                                            "Choose key".to_owned()
                                        } else {
                                            step.key.clone()
                                        })
                                        .size(theme::T_SM),
                                    )
                                    .show_ui(ui, |ui| {
                                        let mut last_group: Option<KeyGroup> = None;
                                        for key in keys::KEYS {
                                            if Some(key.group) != last_group {
                                                ui.add_space(4.0);
                                                ui.label(
                                                    RichText::new(key.group.label())
                                                        .size(theme::T_XS)
                                                        .color(theme::FAINT)
                                                        .family(FontFamily::Monospace),
                                                );
                                                last_group = Some(key.group);
                                            }
                                            if ui
                                                .selectable_label(
                                                    step.key.eq_ignore_ascii_case(key.name),
                                                    key.name,
                                                )
                                                .clicked()
                                            {
                                                step.key = key.name.to_owned();
                                                ui.close();
                                            }
                                        }
                                    });
                                if step.key != old_key {
                                    editor.dirty = true;
                                }

                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Hold time")
                                            .size(theme::T_SM)
                                            .color(theme::MUTED),
                                    );
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut step.hold_ms)
                                                .range(1..=600_000)
                                                .speed(5.0)
                                                .suffix(" ms"),
                                        )
                                        .changed()
                                    {
                                        editor.dirty = true;
                                    }
                                });

                                ui.add_space(4.0);
                                if ui.checkbox(&mut step.flag, "Key-up marker").changed() {
                                    editor.dirty = true;
                                }
                            }
                        } else {
                            ui.label(
                                RichText::new("Select a step to edit its key or timing.")
                                    .size(theme::T_SM)
                                    .color(theme::MUTED),
                            );
                        }

                        if editor.dirty {
                            ui.add_space(10.0);
                            let width = ui.available_width();
                            if ui
                                .add_sized([width, 32.0], theme::primary("Save changes"))
                                .clicked()
                            {
                                save_clicked = true;
                            }
                        }
                    });
            });
        },
    );

    ui.add_space(10.0);
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        theme::section(ui, "Export & manage");
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Saved locally on this PC. Uploading to mouse flash isn't supported yet.",
            )
            .size(theme::T_XS)
            .color(theme::MUTED),
        );
        ui.add_space(8.0);
        let width = ui.available_width();
        let half = ((width - 6.0) / 2.0).max(60.0);
        ui.horizontal(|ui| {
            if ui
                .add_sized([half, 32.0], theme::ghost("Export .ini"))
                .clicked()
            {
                export_ini = true;
            }
            if ui
                .add_sized([half, 32.0], theme::ghost("Export Compx"))
                .clicked()
            {
                export_compx = true;
            }
        });
        if ui
            .add_sized([width, 32.0], theme::danger("Delete macro"))
            .clicked()
        {
            delete_macro = true;
        }
    });

    if rename_clicked {
        app.rename_current();
    }
    if save_clicked {
        app.save_current(true);
    }
    if export_ini {
        app.export_ini();
    }
    if export_compx {
        app.export_compx();
    }
    if delete_macro {
        app.request_delete_macro(macro_index);
    }
}
