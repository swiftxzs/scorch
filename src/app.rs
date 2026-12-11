use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui::{
    self, Align, Align2, Color32, Frame, Layout, Margin, Order, RichText, Stroke, vec2,
};
use serde::{Deserialize, Serialize};

use crate::hid::{Device, HidBackend};
use crate::macros::store::slug;
use crate::macros::{MacroDoc, MacroStore, Step, compx, ini};
use crate::mouse::MouseConfig;
use crate::{keys, pages, theme};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Overview,
    Dpi,
    Buttons,
    Advanced,
    Macros,
    Settings,
    About,
}

impl Page {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Page::Overview => "Overview",
            Page::Dpi => "DPI & Sensor",
            Page::Buttons => "Buttons",
            Page::Advanced => "Power & Advanced",
            Page::Macros => "Macros",
            Page::Settings => "Settings",
            Page::About => "About",
        }
    }

    pub(crate) fn icon(self) -> theme::Icon {
        match self {
            Page::Overview => theme::Icon::Overview,
            Page::Dpi => theme::Icon::Dpi,
            Page::Buttons => theme::Icon::Buttons,
            Page::Advanced => theme::Icon::Advanced,
            Page::Macros => theme::Icon::Macros,
            Page::Settings => theme::Icon::Settings,
            Page::About => theme::Icon::About,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToastKind {
    Ok,
    Err,
    Info,
}

impl ToastKind {
    pub(crate) fn color(self) -> Color32 {
        match self {
            ToastKind::Ok => theme::GREEN,
            ToastKind::Err => theme::RED,
            ToastKind::Info => theme::TEAL,
        }
    }

    pub(crate) fn dim(self) -> Color32 {
        match self {
            ToastKind::Ok => theme::GREEN_DIM,
            ToastKind::Err => theme::RED_DIM,
            ToastKind::Info => theme::TEAL_DIM,
        }
    }

    pub(crate) fn tag(self) -> &'static str {
        match self {
            ToastKind::Ok => "OK",
            ToastKind::Err => "ERR",
            ToastKind::Info => "INFO",
        }
    }
}

pub(crate) struct Toast {
    text: String,
    kind: ToastKind,
    at: Instant,
}

pub(crate) struct LogEntry {
    pub(crate) time: String,
    pub(crate) kind: ToastKind,
    pub(crate) text: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConfirmKind {
    DeleteMacro(usize),
    ResetAll,
}

#[derive(Clone)]
pub(crate) struct Confirm {
    pub(crate) kind: ConfirmKind,
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) confirm_label: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) confirm_delete: bool,
    pub(crate) default_delay_ms: u32,
    pub(crate) default_hold_ms: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            confirm_delete: true,
            default_delay_ms: 100,
            default_hold_ms: 40,
        }
    }
}

pub(crate) struct EditorState {
    pub(crate) selected_macro: usize,
    pub(crate) selected_step: Option<usize>,
    pub(crate) rename_buf: String,
    pub(crate) dirty: bool,
}

pub(crate) struct IgnixApp {
    pub(crate) page: Page,
    pub(crate) device: Device,
    pub(crate) store: MacroStore,
    pub(crate) editor: EditorState,
    pub(crate) settings: Settings,
    /// Settings being edited; `Apply` writes the difference to the mouse.
    pub(crate) draft: MouseConfig,
    /// DPI stage shown in the editor (not necessarily the active one).
    pub(crate) edit_stage: usize,
    pub(crate) linked_dpi: bool,
    pub(crate) log: Vec<LogEntry>,
    pub(crate) toast: Option<Toast>,
    pub(crate) confirm: Option<Confirm>,
    /// Window size checked against the monitor (done once, first frame).
    window_fitted: bool,
    /// Mica backdrop is active: panels are drawn see-through.
    glass: bool,
}

impl IgnixApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        let glass = crate::backdrop::apply(cc);
        let store = MacroStore::load_or_seed();
        let (device, detect_error) = Device::detect();
        let settings = load_settings(&store.dir);
        let editor = EditorState {
            selected_macro: 0,
            selected_step: if store
                .macros
                .first()
                .map(|m| !m.steps.is_empty())
                .unwrap_or(false)
            {
                Some(0)
            } else {
                None
            },
            rename_buf: store
                .macros
                .first()
                .map(|m| m.name.clone())
                .unwrap_or_default(),
            dirty: false,
        };
        let mut app = Self {
            page: Page::Overview,
            draft: device.config().clone(),
            edit_stage: device.dpi_index(),
            linked_dpi: true,
            device,
            store,
            editor,
            settings,
            log: Vec::new(),
            toast: None,
            confirm: None,
            window_fitted: false,
            glass,
        };
        app.log(
            ToastKind::Ok,
            format!(
                "Loaded {} macros from {}",
                app.store.macros.len(),
                app.store.dir.display()
            ),
        );
        match (&app.device, detect_error) {
            (Device::Real(real), _) => {
                let line = match real.last_error() {
                    None => format!(
                        "Connected to {} · {} DPI · {} Hz · {}% battery",
                        real.name(),
                        real.dpi().0,
                        real.polling(),
                        real.battery()
                    ),
                    Some(err) => format!("Found {} · {err}", real.name()),
                };
                app.log(ToastKind::Ok, line);
            }
            (Device::Mock(_), err) => app.log(
                ToastKind::Info,
                format!(
                    "No IGNIX F7 Xtreme found ({}) · using the mock backend",
                    err.unwrap_or_default()
                ),
            ),
        }
        for warning in app.store.warnings.clone() {
            app.log(ToastKind::Err, warning);
        }
        app
    }

    // -----------------------------------------------------------------------
    // State helpers
    // -----------------------------------------------------------------------

    pub(crate) fn current_macro(&self) -> Option<&MacroDoc> {
        self.store.macros.get(self.editor.selected_macro)
    }

    pub(crate) fn select_page(&mut self, page: Page) {
        if page == self.page {
            return;
        }
        if self.page == Page::Macros {
            self.save_dirty();
        }
        self.page = page;
    }

    pub(crate) fn select_macro(&mut self, index: usize) {
        if index >= self.store.macros.len() || index == self.editor.selected_macro {
            return;
        }
        self.save_dirty();
        self.editor.selected_macro = index;
        self.editor.selected_step = self.store.macros[index].steps.first().map(|_| 0usize);
        self.editor.rename_buf = self.store.macros[index].name.clone();
    }

    pub(crate) fn select_step(&mut self, index: usize) {
        if let Some(mac) = self.current_macro()
            && index < mac.steps.len()
        {
            self.editor.selected_step = Some(index);
        }
    }

    pub(crate) fn save_current(&mut self, announce: bool) {
        let index = self.editor.selected_macro;
        match self.store.save_macro(index) {
            Ok(()) => {
                self.editor.dirty = false;
                let name = self
                    .current_macro()
                    .map(|m| m.name.clone())
                    .unwrap_or_else(|| "macro".to_owned());
                if announce {
                    self.notify(ToastKind::Ok, format!("Saved {name}"));
                } else {
                    self.log(ToastKind::Info, format!("Auto-saved {name}"));
                }
            }
            Err(err) => self.notify(ToastKind::Err, format!("Save failed: {err}")),
        }
    }

    pub(crate) fn save_dirty(&mut self) {
        if self.editor.dirty {
            self.save_current(false);
        }
    }

    pub(crate) fn new_macro(&mut self) {
        self.save_dirty();
        let base = format!("Macro {}", self.store.macros.len() + 1);
        let mut mac = MacroDoc::new(base);
        mac.steps
            .push(Step::delay(self.settings.default_delay_ms.max(1)));
        match self.store.add(mac) {
            Ok(index) => {
                self.editor.selected_macro = index;
                self.editor.selected_step = Some(0);
                self.editor.rename_buf = self.store.macros[index].name.clone();
                self.editor.dirty = false;
                self.notify(
                    ToastKind::Ok,
                    format!("Created {}", self.store.macros[index].name),
                );
            }
            Err(err) => self.notify(ToastKind::Err, format!("Could not create macro: {err}")),
        }
    }

    pub(crate) fn delete_macro_now(&mut self, index: usize) {
        if index >= self.store.macros.len() {
            return;
        }
        let name = self.store.macros[index].name.clone();
        match self.store.delete(index) {
            Ok(()) => {
                self.editor.selected_macro = index.min(self.store.macros.len().saturating_sub(1));
                self.editor.selected_step = self
                    .current_macro()
                    .and_then(|m| (!m.steps.is_empty()).then_some(0));
                self.editor.rename_buf = self
                    .current_macro()
                    .map(|m| m.name.clone())
                    .unwrap_or_default();
                self.editor.dirty = false;
                self.notify(ToastKind::Ok, format!("Deleted {name}"));
            }
            Err(err) => self.notify(ToastKind::Err, format!("Delete failed: {err}")),
        }
    }

    pub(crate) fn request_delete_macro(&mut self, index: usize) {
        if index >= self.store.macros.len() {
            return;
        }
        if !self.settings.confirm_delete {
            self.delete_macro_now(index);
            return;
        }
        let name = self.store.macros[index].name.clone();
        self.confirm = Some(Confirm {
            kind: ConfirmKind::DeleteMacro(index),
            title: "Delete macro".to_owned(),
            body: format!(
                "Delete {name:?}? Its .ini file will be removed from the local macro library."
            ),
            confirm_label: "Delete macro".to_owned(),
        });
    }

    pub(crate) fn request_reset(&mut self) {
        self.confirm = Some(Confirm {
            kind: ConfirmKind::ResetAll,
            title: "Reset macro library".to_owned(),
            body: "All replica macros will be removed and the three demo macros restored. This cannot be undone."
                .to_owned(),
            confirm_label: "Reset library".to_owned(),
        });
    }

    pub(crate) fn reset_demos(&mut self) {
        match self.store.reset_to_demos() {
            Ok(()) => {
                self.editor.selected_macro = 0;
                self.editor.selected_step = Some(0);
                self.editor.rename_buf = self
                    .store
                    .macros
                    .first()
                    .map(|m| m.name.clone())
                    .unwrap_or_default();
                self.editor.dirty = false;
                self.notify(ToastKind::Ok, "Demo macro library restored");
            }
            Err(err) => self.notify(ToastKind::Err, format!("Reset failed: {err}")),
        }
    }

    pub(crate) fn add_step(&mut self, step: Step) {
        let index = self.editor.selected_macro;
        let Some(mac) = self.store.macros.get_mut(index) else {
            return;
        };
        let at = self
            .editor
            .selected_step
            .map(|s| (s + 1).min(mac.steps.len()))
            .unwrap_or(mac.steps.len());
        mac.steps.insert(at, step);
        self.editor.selected_step = Some(at);
        self.editor.dirty = true;
    }

    pub(crate) fn add_delay(&mut self) {
        self.add_step(Step::delay(self.settings.default_delay_ms.max(1)));
    }

    pub(crate) fn add_key(&mut self) {
        let mut step = Step::key(keys::default_name());
        step.hold_ms = self.settings.default_hold_ms.clamp(1, 600_000);
        self.add_step(step);
    }

    pub(crate) fn duplicate_step(&mut self) {
        let Some(index) = self.editor.selected_step else {
            return;
        };
        let macro_index = self.editor.selected_macro;
        let Some(mac) = self.store.macros.get_mut(macro_index) else {
            return;
        };
        if let Some(step) = mac.steps.get(index).cloned() {
            let at = index + 1;
            mac.steps.insert(at, step);
            self.editor.selected_step = Some(at);
            self.editor.dirty = true;
        }
    }

    pub(crate) fn move_step(&mut self, up: bool) {
        let Some(index) = self.editor.selected_step else {
            return;
        };
        let macro_index = self.editor.selected_macro;
        let Some(mac) = self.store.macros.get_mut(macro_index) else {
            return;
        };
        if up && index > 0 {
            mac.steps.swap(index, index - 1);
            self.editor.selected_step = Some(index - 1);
            self.editor.dirty = true;
        } else if !up && index + 1 < mac.steps.len() {
            mac.steps.swap(index, index + 1);
            self.editor.selected_step = Some(index + 1);
            self.editor.dirty = true;
        }
    }

    pub(crate) fn delete_step(&mut self) {
        let Some(index) = self.editor.selected_step else {
            return;
        };
        let macro_index = self.editor.selected_macro;
        let Some(mac) = self.store.macros.get_mut(macro_index) else {
            return;
        };
        if index < mac.steps.len() {
            mac.steps.remove(index);
            self.editor.selected_step = if mac.steps.is_empty() {
                None
            } else {
                Some(index.min(mac.steps.len() - 1))
            };
            self.editor.dirty = true;
        }
    }

    pub(crate) fn rename_current(&mut self) {
        let new_name = self.editor.rename_buf.trim().to_owned();
        let index = self.editor.selected_macro;
        match self.store.rename(index, &new_name) {
            Ok(()) => {
                self.editor.rename_buf = self
                    .store
                    .macros
                    .get(index)
                    .map(|m| m.name.clone())
                    .unwrap_or(new_name);
                self.editor.dirty = false;
                self.notify(ToastKind::Ok, "Macro renamed");
            }
            Err(err) => self.notify(ToastKind::Err, err),
        }
    }

    pub(crate) fn apply_device(&mut self) {
        self.save_dirty();
        let draft = self.draft.clone();
        let result = self.device.apply(&draft);
        // Show what the mouse actually holds now, also after a failure.
        self.draft = self.device.config().clone();
        self.edit_stage = self.edit_stage.min(self.draft.stage_count - 1);
        match result {
            Ok(()) => self.notify(ToastKind::Ok, "Settings saved to the mouse"),
            Err(err) => self.notify(ToastKind::Err, format!("Not saved: {err}")),
        }
    }

    /// Discard unapplied edits.
    pub(crate) fn revert_device(&mut self) {
        self.draft = self.device.config().clone();
        self.edit_stage = self.edit_stage.min(self.draft.stage_count - 1);
    }

    /// True when the draft differs from what the mouse holds.
    pub(crate) fn device_modified(&self) -> bool {
        &self.draft != self.device.config()
    }

    pub(crate) fn download_current(&mut self) {
        let Some(mac) = self.current_macro().cloned() else {
            self.notify(ToastKind::Err, "No macro selected");
            return;
        };
        match self.device.download_macro(&mac.name, mac.steps.len()) {
            Ok(()) => self.notify(
                ToastKind::Ok,
                format!(
                    "Downloaded {} ({} steps) to the device",
                    mac.name,
                    mac.steps.len()
                ),
            ),
            Err(err) => self.notify(ToastKind::Err, err),
        }
    }

    // -----------------------------------------------------------------------
    // Import / export
    // -----------------------------------------------------------------------

    pub(crate) fn import_ini(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Scorch macro", &["ini"])
            .set_title("Import macro .ini")
            .pick_file()
        else {
            return;
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                self.notify(ToastKind::Err, format!("Read failed: {err}"));
                return;
            }
        };
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Imported Macro".to_owned());
        match ini::parse(&stem, &text) {
            Ok(mac) => {
                let steps = mac.steps.len();
                match self.store.add(mac) {
                    Ok(index) => {
                        self.select_macro(index);
                        self.editor.dirty = false;
                        self.notify(
                            ToastKind::Ok,
                            format!(
                                "Imported {} · {} steps",
                                self.store.macros[index].name, steps
                            ),
                        );
                    }
                    Err(err) => self.notify(ToastKind::Err, format!("Import failed: {err}")),
                }
            }
            Err(err) => self.notify(ToastKind::Err, format!("Parse failed: {err}")),
        }
    }

    pub(crate) fn import_compx(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Compx container", &["compx", "ini"])
            .set_title("Import Compx container")
            .pick_file()
        else {
            return;
        };
        let data = match std::fs::read(&path) {
            Ok(data) => data,
            Err(err) => {
                self.notify(ToastKind::Err, format!("Read failed: {err}"));
                return;
            }
        };
        match compx::read(&data) {
            Ok(import) => {
                let steps = import.mac.steps.len();
                let name = import.mac.name.clone();
                match self.store.add(import.mac) {
                    Ok(index) => {
                        self.select_macro(index);
                        self.editor.dirty = false;
                        let loaded = self.store.macros[index].name.clone();
                        self.notify(
                            ToastKind::Ok,
                            if loaded == name {
                                format!("Imported Compx {loaded} · {steps} steps")
                            } else {
                                format!("Imported Compx as {loaded} · {steps} steps")
                            },
                        );
                        for note in import.notes.iter().take(3) {
                            self.log(ToastKind::Info, note.clone());
                        }
                        if import.notes.len() > 3 {
                            self.log(
                                ToastKind::Info,
                                format!("{} more Compx repair notes", import.notes.len() - 3),
                            );
                        }
                    }
                    Err(err) => self.notify(ToastKind::Err, format!("Import failed: {err}")),
                }
            }
            Err(err) => self.notify(ToastKind::Err, err),
        }
    }

    pub(crate) fn export_ini(&mut self) {
        self.save_dirty();
        let Some(mac) = self.current_macro().cloned() else {
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Scorch macro", &["ini"])
            .set_file_name(format!("{}.ini", slug(&mac.name)))
            .set_title("Export macro .ini")
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, ini::render(&mac)) {
            Ok(()) => self.notify(ToastKind::Ok, format!("Exported {}", path.display())),
            Err(err) => self.notify(ToastKind::Err, format!("Export failed: {err}")),
        }
    }

    pub(crate) fn export_compx(&mut self) {
        self.save_dirty();
        let Some(mac) = self.current_macro().cloned() else {
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Compx container", &["compx", "ini"])
            .set_file_name(format!("{}.compx", slug(&mac.name)))
            .set_title("Export Compx container")
            .save_file()
        else {
            return;
        };
        match std::fs::write(&path, compx::write(&mac)) {
            Ok(()) => self.notify(
                ToastKind::Ok,
                format!("Exported Compx · {}", path.display()),
            ),
            Err(err) => self.notify(ToastKind::Err, format!("Export failed: {err}")),
        }
    }

    pub(crate) fn export_all(&mut self) {
        self.save_dirty();
        let Some(dir) = rfd::FileDialog::new()
            .set_title("Export every macro as .ini")
            .pick_folder()
        else {
            return;
        };
        match self.store.export_all_to(&dir) {
            Ok(count) => self.notify(
                ToastKind::Ok,
                format!("Exported {count} macros to {}", dir.display()),
            ),
            Err(err) => self.notify(ToastKind::Err, format!("Export failed: {err}")),
        }
    }

    // -----------------------------------------------------------------------
    // Feedback
    // -----------------------------------------------------------------------

    pub(crate) fn log(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.log.push(LogEntry {
            time: clock(),
            kind,
            text: text.into(),
        });
        if self.log.len() > 80 {
            let drop = self.log.len() - 80;
            self.log.drain(0..drop);
        }
    }

    pub(crate) fn notify(&mut self, kind: ToastKind, text: impl Into<String>) {
        let text = text.into();
        self.log(kind, text.clone());
        self.toast = Some(Toast {
            text,
            kind,
            at: Instant::now(),
        });
    }

    pub(crate) fn save_settings(&mut self) {
        let path = self.store.dir.join("settings.json");
        if let Ok(json) = serde_json::to_string_pretty(&self.settings)
            && let Err(err) = std::fs::write(&path, json)
        {
            self.log(ToastKind::Err, format!("Could not save settings: {err}"));
        }
    }

    // -----------------------------------------------------------------------
    // Chrome
    // -----------------------------------------------------------------------

    fn sidebar(&mut self, root: &mut egui::Ui) {
        egui::Panel::left("sidebar")
            .exact_size(224.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(theme::glass(theme::SIDEBAR, self.glass, 0))
                    .stroke(Stroke::new(1.0, theme::BORDER_SOFT))
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(root, |ui| {
                // Wordmark.
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    theme::logo(ui, 26.0);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Scorch")
                            .size(15.0)
                            .color(theme::TEXT)
                            .strong(),
                    );
                });
                ui.add_space(22.0);

                ui.spacing_mut().item_spacing.y = 2.0;
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    theme::section(ui, "Device");
                });
                ui.add_space(4.0);
                for page in [Page::Overview, Page::Dpi, Page::Buttons, Page::Advanced] {
                    self.nav(ui, page, None);
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    theme::section(ui, "Library");
                });
                ui.add_space(4.0);
                self.nav(ui, Page::Macros, Some(self.store.macros.len()));
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    theme::section(ui, "App");
                });
                ui.add_space(4.0);
                self.nav(ui, Page::Settings, None);
                self.nav(ui, Page::About, None);

                ui.add_space((ui.available_height() - 104.0).max(8.0));
                self.sidebar_device(ui);
            });
    }

    fn nav(&mut self, ui: &mut egui::Ui, page: Page, badge: Option<usize>) {
        if theme::nav_item(ui, page.icon(), page.label(), self.page == page, badge).clicked() {
            self.select_page(page);
        }
    }

    /// Connection and battery, pinned to the bottom of the sidebar.
    fn sidebar_device(&self, ui: &mut egui::Ui) {
        theme::hairline(ui);
        ui.add_space(14.0);
        let connected = self.device.connected();
        let real = self.device.is_real();
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.label(
                    RichText::new(self.device.name())
                        .size(12.5)
                        .color(theme::TEXT),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    theme::dot(ui, if connected { theme::ACCENT } else { theme::RED }, 6.0);
                    let state = match (real, connected) {
                        (true, true) => self.device.backend_label().to_uppercase(),
                        (true, false) => "OFFLINE".to_owned(),
                        (false, _) => "SIMULATED".to_owned(),
                    };
                    ui.label(
                        RichText::new(state)
                            .font(theme::mono(10.0))
                            .color(theme::MUTED),
                    );
                });
                let width = ui.available_width() - 6.0;
                if connected {
                    let pct = self.device.battery().min(100);
                    ui.horizontal(|ui| {
                        theme::battery_bar(ui, pct, width - 44.0);
                        ui.label(
                            RichText::new(format!("{pct:>3}%"))
                                .font(theme::mono(11.0))
                                .color(theme::MID),
                        );
                    });
                } else {
                    ui.label(
                        RichText::new(if real {
                            "Move the mouse to wake it."
                        } else {
                            "Plug in the receiver to connect."
                        })
                        .size(11.0)
                        .color(theme::FAINT),
                    );
                }
            });
        });
    }

    fn status_bar(&mut self, root: &mut egui::Ui) {
        egui::Panel::bottom("status_bar")
            .exact_size(26.0)
            .frame(
                Frame::new()
                    .fill(theme::glass(theme::PANEL, self.glass, 0))
                    .stroke(Stroke::new(1.0, theme::BORDER_SOFT))
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(root, |ui| {
                ui.horizontal_centered(|ui| {
                    let (label, color) = if self.editor.dirty {
                        ("UNSAVED MACRO", theme::AMBER)
                    } else if self.device_modified() {
                        ("CHANGES NOT APPLIED", theme::AMBER)
                    } else {
                        ("READY", theme::ACCENT)
                    };
                    theme::dot(ui, color, 5.0);
                    ui.label(RichText::new(label).font(theme::mono(10.0)).color(color));
                    ui.add_space(6.0);
                    let last = self
                        .log
                        .last()
                        .map(|entry| entry.text.clone())
                        .unwrap_or_else(|| "No activity".to_owned());
                    ui.label(RichText::new(last).size(11.0).color(theme::MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .font(theme::mono(10.0))
                                .color(theme::FAINT),
                        );
                    });
                });
            });
    }

    fn toast_ui(&mut self, ctx: &egui::Context) {
        if self
            .toast
            .as_ref()
            .is_some_and(|toast| toast.at.elapsed() > Duration::from_secs(4))
        {
            self.toast = None;
        }
        let Some(toast) = &self.toast else {
            return;
        };
        let remaining = Duration::from_secs(4).saturating_sub(toast.at.elapsed());
        egui::Area::new(egui::Id::unique("toast"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, vec2(-20.0, -38.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(theme::CARD)
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 9))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 4],
                        blur: 12,
                        spread: 0,
                        color: Color32::from_black_alpha(60),
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            theme::badge(
                                ui,
                                toast.kind.tag(),
                                toast.kind.color(),
                                toast.kind.dim(),
                            );
                            ui.label(RichText::new(&toast.text).size(11.0).color(theme::TEXT));
                        });
                    });
            });
        ctx.request_repaint_after(remaining);
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(confirm) = self.confirm.clone() else {
            return;
        };
        let mut open = true;
        let mut cancelled = false;
        let mut action = None;
        egui::Window::new(confirm.title.as_str())
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .min_width(420.0)
            .max_width(420.0)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(RichText::new(&confirm.body).size(12.0).color(theme::MID));
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(theme::danger(confirm.confirm_label.clone()))
                        .clicked()
                    {
                        action = Some(confirm.kind);
                    }
                    if ui.add(theme::ghost("Cancel")).clicked() {
                        action = None;
                        cancelled = true;
                    }
                });
            });
        if let Some(kind) = action {
            match kind {
                ConfirmKind::DeleteMacro(index) => self.delete_macro_now(index),
                ConfirmKind::ResetAll => self.reset_demos(),
            }
            self.confirm = None;
        } else if !open || cancelled {
            self.confirm = None;
        }
    }

    /// On small screens or high display scaling the preferred size can be
    /// larger than the monitor. Shrink and centre the window once the
    /// monitor size is known.
    fn fit_window(&mut self, ctx: &egui::Context) {
        if self.window_fitted {
            return;
        }
        let Some(monitor) = ctx.input(|i| i.viewport().monitor_size) else {
            return;
        };
        self.window_fitted = true;
        let want = vec2(WINDOW_SIZE[0], WINDOW_SIZE[1]);
        // Leave room for the taskbar and window frame.
        let room = vec2(monitor.x * 0.94, monitor.y * 0.86);
        if want.x <= room.x && want.y <= room.y {
            return;
        }
        let size = want.min(room);
        let min = vec2(WINDOW_MIN[0], WINDOW_MIN[1]).min(size);
        ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(min));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        let corner = ((monitor - size) * 0.5).max(vec2(0.0, 0.0));
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
            corner.x,
            (corner.y - 16.0).max(0.0),
        )));
    }

    /// Re-read the real mouse every few seconds. Drafts the user has not
    /// touched follow the mouse; edited drafts are left alone.
    fn sync_device(&mut self, ctx: &egui::Context) {
        // Poll faster while the mouse is away so it comes back quickly.
        let every = if self.device.is_real() && self.device.connected() {
            Duration::from_secs(3)
        } else {
            Duration::from_secs(1)
        };
        let was_real = self.device.is_real();
        let before = (self.device.config().clone(), self.device.connected());
        if self.device.poll(every) {
            if !was_real {
                self.log(
                    ToastKind::Info,
                    "Receiver found · switched from the simulated mouse",
                );
            }
            let now = self.device.config().clone();
            let connected = self.device.connected();
            if self.draft == before.0 {
                self.draft = now.clone();
            } else {
                // Keep the user's edits, but follow the mouse's own
                // DPI and polling buttons.
                if self.draft.active_stage == before.0.active_stage {
                    self.draft.active_stage = now.active_stage;
                }
                if self.draft.polling == before.0.polling {
                    self.draft.polling = now.polling;
                }
            }
            self.edit_stage = self.edit_stage.min(self.draft.stage_count - 1);
            if connected != before.1 {
                let text = if connected {
                    "Mouse connected".to_owned()
                } else {
                    let reason = self
                        .device
                        .real()
                        .and_then(|r| r.last_error())
                        .unwrap_or("no reply")
                        .to_owned();
                    format!("Mouse offline · {reason}")
                };
                self.log(ToastKind::Info, text);
            }
        }
        ctx.request_repaint_after(every);
    }

    fn central(&mut self, root: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(theme::glass(theme::BG, self.glass, 150))
                    .inner_margin(Margin::symmetric(28, 22)),
            )
            .show(root, |ui| match self.page {
                Page::Overview => pages::overview::show(self, ui),
                Page::Dpi => pages::device::show_dpi(self, ui),
                Page::Buttons => pages::buttons::show(self, ui),
                Page::Advanced => pages::advanced::show(self, ui),
                Page::Macros => pages::macro_editor::show(self, ui),
                Page::Settings => pages::settings::show(self, ui),
                Page::About => pages::about::show(self, ui),
            });
    }
}

impl eframe::App for IgnixApp {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        self.fit_window(ctx);
        self.sync_device(ctx);
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            self.save_current(true);
        }

        self.status_bar(root);
        self.sidebar(root);
        self.central(root);
        self.toast_ui(ctx);
        self.confirm_dialog(ctx);
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        if self.glass {
            [0.0; 4]
        } else {
            visuals.panel_fill.to_normalized_gamma_f32()
        }
    }
}

impl Drop for IgnixApp {
    fn drop(&mut self) {
        if self.editor.dirty {
            let _ = self.store.save_macro(self.editor.selected_macro);
        }
        self.save_settings();
    }
}

fn clock() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

fn load_settings(dir: &std::path::Path) -> Settings {
    let path = dir.join("settings.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Preferred and smallest window size, in points (scale-independent).
const WINDOW_SIZE: [f32; 2] = [1320.0, 840.0];
const WINDOW_MIN: [f32; 2] = [960.0, 620.0];

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(WINDOW_MIN)
            .with_title("Scorch")
            .with_transparent(true)
            .with_icon(egui::IconData {
                rgba: include_bytes!("../assets/scorch_64.rgba").to_vec(),
                width: 64,
                height: 64,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "Scorch",
        options,
        Box::new(|cc| Ok(Box::new(IgnixApp::new(cc)))),
    )
}
