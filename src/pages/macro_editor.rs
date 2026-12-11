use eframe::egui::{
    self, Align, Align2, FontFamily, Layout, RichText, ScrollArea, Sense, pos2, vec2,
};

use crate::app::IgnixApp;
use crate::keys::{self, KeyGroup};
use crate::macros::HeaderMode;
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
    // Narrow windows (small screens, high scaling) get slimmer side columns.
    let (left, right) = if total < 860.0 {
        (190.0, 240.0)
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
            inspector(app, ui, body_h);
        });
    });
}

fn header(app: &mut IgnixApp, ui: &mut egui::Ui) {
    theme::page_header(
        ui,
        "Macro Editor",
        "Line-format .ini grammar + binary Compx container · recovered from the 32-bit build",
        |ui| {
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
            } else {
                theme::badge(ui, "SAVED", theme::GREEN, theme::GREEN_DIM);
            }
        },
    );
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
                    ui.label(RichText::new("No macros yet").size(22.0).color(theme::TEXT));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(
                            "Create a macro or import an .ini / Compx container recovered from the original.",
                        )
                        .size(10.5)
                        .color(theme::MUTED),
                    );
                    ui.add_space(12.0);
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
            theme::section(ui, "Catalog");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                theme::badge(
                    ui,
                    &format!("{}", app.store.macros.len()),
                    theme::MUTED,
                    theme::CARD_HOVER,
                );
            });
        });
        ui.add_space(4.0);
        let width = ui.available_width();
        if ui
            .add_sized([width, 34.0], theme::primary("+ New macro"))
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
                            macro_doc.name.clone(),
                            macro_doc.steps.len(),
                            macro_doc.header.label().to_owned(),
                        )
                    };
                    if theme::macro_row(ui, &name, steps, &kind, selected).clicked() {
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
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                theme::section(ui, "Sequence");
                ui.label(
                    RichText::new(&name)
                        .size(13.0)
                        .color(theme::TEXT)
                        .family(FontFamily::Proportional),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(mac) = app.store.macros.get(macro_index) {
                    theme::badge(
                        ui,
                        &format!("{} STEPS", mac.steps.len()),
                        theme::MUTED,
                        theme::CARD_HOVER,
                    );
                }
            });
        });
        ui.add_space(6.0);

        let has_step = app.editor.selected_step.is_some();
        let selected = app.editor.selected_step.unwrap_or(0);
        let step_count = app
            .store
            .macros
            .get(macro_index)
            .map(|m| m.steps.len())
            .unwrap_or(0);
        let can_up = has_step && selected > 0;
        let can_down = has_step && selected + 1 < step_count;

        ui.horizontal_wrapped(|ui| {
            if ui.add(theme::ghost_small("+ Delay")).clicked() {
                app.add_delay();
            }
            if ui.add(theme::ghost_small("+ Key")).clicked() {
                app.add_key();
            }
            if ui
                .add_enabled(has_step, theme::ghost_small("Duplicate"))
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

        let rows: Vec<(bool, String, String, String)> = app
            .store
            .macros
            .get(macro_index)
            .map(|mac| {
                mac.steps
                    .iter()
                    .map(|step| {
                        (
                            step.is_delay(),
                            step.action(),
                            step.detail(),
                            step.time_label(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();

        let list_h = (ui.available_height() - 28.0).max(80.0);
        ScrollArea::vertical()
            .id_salt("step_list")
            .max_height(list_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if rows.is_empty() {
                    ui.add_space(40.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("No steps yet").size(13.0).color(theme::MUTED));
                        ui.label(
                            RichText::new("Add a delay or a key row to start the sequence.")
                                .size(9.8)
                                .color(theme::FAINT),
                        );
                    });
                }
                for (index, (is_delay, action, detail, time)) in rows.iter().enumerate() {
                    let selected = app.editor.selected_step == Some(index);
                    if theme::step_row(ui, index, *is_delay, action, detail, time, selected)
                        .clicked()
                    {
                        select_step = Some(index);
                    }
                    ui.add_space(3.0);
                }
            });

        ui.add_space(4.0);
        theme::hairline(ui);
        ui.horizontal(|ui| {
            if let Some(mac) = app.store.macros.get(macro_index) {
                ui.label(
                    RichText::new(format!(
                        "{} timing · {} total",
                        theme::human_ms(mac.total_ms()),
                        theme::human_ms(mac.steps.iter().map(|s| s.hold_ms).sum())
                    ))
                    .size(9.5)
                    .color(theme::FAINT)
                    .family(FontFamily::Monospace),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new("LINE FORMAT · UTF-8")
                        .size(8.0)
                        .color(theme::FAINT)
                        .family(FontFamily::Monospace),
                );
            });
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
        theme::mono(9.5),
        theme::FAINT,
    );
    painter.text(
        pos2(rect.left() + 54.0, y),
        Align2::LEFT_CENTER,
        "TYPE",
        theme::mono(9.5),
        theme::FAINT,
    );
    painter.text(
        pos2(rect.left() + 92.0, y),
        Align2::LEFT_CENTER,
        "ACTION / DETAIL",
        theme::mono(9.5),
        theme::FAINT,
    );
    painter.text(
        pos2(rect.right() - 12.0, y),
        Align2::RIGHT_CENTER,
        "TIME",
        theme::mono(9.5),
        theme::FAINT,
    );
}

// ---------------------------------------------------------------------------
// Right column
// ---------------------------------------------------------------------------

fn inspector(app: &mut IgnixApp, ui: &mut egui::Ui, body_h: f32) {
    let macro_index = app.editor.selected_macro;
    // Card frames add their margin and stroke outside the size we give them.
    let frame_extra = 38.0;
    let actions_h = 140.0 + frame_extra;
    let props_h = (body_h - actions_h - 10.0 - frame_extra).max(240.0);
    let can_send = !app.device.is_real();

    let mut rename_clicked = false;
    let mut export_ini = false;
    let mut export_compx = false;
    let mut download = false;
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
                        ui.horizontal(|ui| {
                            theme::section(ui, "Inspector");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if editor.dirty {
                                    theme::badge(
                                        ui,
                                        "MODIFIED",
                                        theme::AMBER,
                                        theme::AMBER_DIM,
                                    );
                                }
                            });
                        });
                        ui.add_space(4.0);

                        theme::section(ui, "Name");
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut editor.rename_buf)
                                .desired_width(f32::INFINITY)
                                .hint_text("Macro name"),
                        );
                        if response.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter))
                        {
                            rename_clicked = true;
                        }
                        if response.changed() {
                            // The rename is committed explicitly; the buffer is
                            // separate from the persisted macro name.
                        }
                        ui.horizontal(|ui| {
                            if ui.add(theme::ghost_small("Rename")).clicked() {
                                rename_clicked = true;
                            }
                            ui.label(
                                RichText::new("stored as <name>.ini")
                                    .size(8.3)
                                    .color(theme::FAINT),
                            );
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            theme::section(ui, "Header / type");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(mac.header.code_label(mac.repeat))
                                        .size(9.0)
                                        .color(theme::TEAL)
                                        .family(FontFamily::Monospace),
                                );
                            });
                        });
                        ui.add_space(2.0);
                        let gap = 6.0;
                        let seg_w = ((ui.available_width() - gap) / 2.0).max(70.0);
                        for pair in [
                            [HeaderMode::Default, HeaderMode::Toggle],
                            [HeaderMode::Hold, HeaderMode::Repeat],
                        ] {
                            ui.horizontal(|ui| {
                                for mode in pair {
                                    let selected = mac.header == mode;
                                    if theme::segment(
                                        ui,
                                        &mode.label().to_uppercase(),
                                        selected,
                                        seg_w,
                                    )
                                    .clicked()
                                    {
                                        mac.header = mode;
                                        editor.dirty = true;
                                    }
                                }
                            });
                        }
                        if mac.header == HeaderMode::Repeat {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Count").size(10.5).color(theme::MUTED));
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
                                .size(9.0)
                                .color(theme::FAINT),
                        );

                        ui.add_space(8.0);
                        theme::hairline(ui);
                        ui.add_space(4.0);

                        let step_count = mac.steps.len();
                        if let Some(selected) = editor
                            .selected_step
                            .filter(|selected| *selected < step_count)
                        {
                            let step = &mut mac.steps[selected];
                            ui.horizontal(|ui| {
                                theme::section(ui, "Selected step");
                                ui.with_layout(
                                    Layout::right_to_left(Align::Center),
                                    |ui| {
                                        let (text, fg, bg) = if step.is_delay() {
                                            ("DELAY", theme::AMBER, theme::AMBER_DIM)
                                        } else {
                                            ("KEY", theme::TEAL, theme::TEAL_DIM)
                                        };
                                        theme::badge(ui, text, fg, bg);
                                    },
                                );
                            });
                            ui.add_space(2.0);

                            if step.is_delay() {
                                theme::section(ui, "Duration");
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
                                ui.label(
                                    RichText::new(
                                        "A timing row is written verbatim as `<ms>ms` in the .ini file.",
                                    )
                                    .size(9.0)
                                    .color(theme::FAINT),
                                );
                            } else {
                                theme::section(ui, "Key");
                                let old_key = step.key.clone();
                                let old_hold = step.hold_ms;
                                let old_flag = step.flag;
                                egui::ComboBox::from_id_salt("macro_key_picker")
                                    .width(ui.available_width() - 8.0)
                                    .selected_text(
                                        RichText::new(if step.key.is_empty() {
                                            "Choose key".to_owned()
                                        } else {
                                            format!("{}   (0x{:02X})", step.key, step.key_code().unwrap_or(0))
                                        })
                                        .size(11.0),
                                    )
                                    .show_ui(ui, |ui| {
                                        let mut last_group: Option<KeyGroup> = None;
                                        for key in keys::KEYS {
                                            if Some(key.group) != last_group {
                                                ui.add_space(3.0);
                                                ui.label(
                                                    RichText::new(key.group.label())
                                                        .size(8.0)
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

                                ui.add_space(4.0);
                                theme::section(ui, "Hold time");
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
                                if step.hold_ms != old_hold {
                                    editor.dirty = true;
                                }

                                ui.add_space(4.0);
                                if ui
                                    .checkbox(&mut step.flag, "Trailing marker 1")
                                    .changed()
                                {
                                    editor.dirty = true;
                                }
                                if step.flag != old_flag {
                                    editor.dirty = true;
                                }
                                ui.label(
                                    RichText::new(
                                        "Key rows serialize as `<key> <hold> <0|1>`; in Compx the marker rides in an extra stream field.",
                                    )
                                    .size(9.0)
                                    .color(theme::FAINT),
                                );
                            }

                            ui.add_space(6.0);
                            theme::inset().show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(step.ini_line())
                                        .size(10.5)
                                        .color(theme::TEAL)
                                        .family(FontFamily::Monospace),
                                );
                                let code = step
                                    .key_code()
                                    .map(|code| format!("HID code 0x{code:02X}"))
                                    .unwrap_or_else(|| "text row".to_owned());
                                ui.label(
                                    RichText::new(code)
                                        .size(8.3)
                                        .color(theme::FAINT)
                                        .family(FontFamily::Monospace),
                                );
                            });
                        } else {
                            ui.label(
                                RichText::new("No step selected")
                                    .size(12.0)
                                    .color(theme::MUTED),
                            );
                            ui.label(
                                RichText::new("Pick a row in the sequence to edit its key, timing or marker.")
                                    .size(9.2)
                                    .color(theme::FAINT),
                            );
                        }

                        ui.add_space(8.0);
                        let width = ui.available_width();
                        if editor.dirty
                            && ui
                                .add_sized([width, 34.0], theme::primary("Save changes"))
                                .clicked()
                            {
                                save_clicked = true;
                            }
                    });
            });
        },
    );

    ui.add_space(10.0);
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            theme::section(ui, "Actions");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} STEPS",
                        app.store.macros[macro_index].steps.len()
                    ))
                    .size(10.0)
                    .color(theme::FAINT),
                );
            });
        });
        ui.add_space(4.0);
        let width = ui.available_width();
        let send = ui
            .add_enabled_ui(can_send, |ui| {
                ui.add_sized([width, 34.0], theme::primary("Send to device"))
            })
            .inner;
        if send.clicked() {
            download = true;
        }
        if !can_send {
            send.on_disabled_hover_text(
                "Writing macros to this mouse is not supported yet. Export them instead.",
            );
        }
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
    if download {
        app.download_current();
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
