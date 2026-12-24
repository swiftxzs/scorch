use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, Frame, Layout, Margin, Order, RichText, Stroke, vec2,
};
use serde::{Deserialize, Serialize};

use crate::hid::{DeviceSnapshot, DeviceWorker, WorkerEvent};
use crate::macros::model::MAX_STEPS;
use crate::macros::store::{atomic_write, slug};
use crate::macros::{MacroDoc, MacroStore, Step, compx, ini};
use crate::mouse::MouseConfig;
use crate::profiles::ProfileStore;
use crate::tray::TrayIcon;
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
    pub(crate) tray_icon: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            confirm_delete: true,
            default_delay_ms: 100,
            default_hold_ms: 40,
            tray_icon: true,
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
    pub(crate) device: DeviceSnapshot,
    pub(crate) worker: DeviceWorker,
    pub(crate) applying: bool,
    pub(crate) store: MacroStore,
    pub(crate) profiles: ProfileStore,
    pub(crate) profile_name_buf: String,
    pub(crate) editor: EditorState,
    pub(crate) settings: Settings,
    /// Settings being edited; `Apply` writes the difference to the mouse.
    pub(crate) draft: MouseConfig,
    /// DPI stage shown in the editor (not necessarily the active one).
    pub(crate) edit_stage: usize,
    pub(crate) linked_dpi: bool,
    pub(crate) toast: Option<Toast>,
    pub(crate) confirm: Option<Confirm>,
    tray: Option<TrayIcon>,
    low_battery_warned: bool,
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
        let profiles = ProfileStore::load(&store.dir);
        let settings = load_settings(&store.dir);
        let tray = if settings.tray_icon {
            TrayIcon::new(theme::LOGO_64)
        } else {
            None
        };
        let device = DeviceSnapshot::connecting();
        let worker = DeviceWorker::spawn(cc.egui_ctx.clone());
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
        Self {
            page: Page::Overview,
            draft: device.config().clone(),
            edit_stage: device.dpi_index(),
            linked_dpi: true,
            device,
            worker,
            applying: false,
            store,
            profiles,
            profile_name_buf: String::new(),
            editor,
            settings,
            toast: None,
            confirm: None,
            tray,
            low_battery_warned: false,
            window_fitted: false,
            glass,
        }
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
                if announce {
                    let name = self
                        .current_macro()
                        .map(|m| m.name.clone())
                        .unwrap_or_else(|| "macro".to_owned());
                    self.notify(ToastKind::Ok, format!("Saved {name}"));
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
            body: format!("Delete {name:?}? Its file will be removed from the macro library."),
            confirm_label: "Delete macro".to_owned(),
        });
    }

    pub(crate) fn request_reset(&mut self) {
        self.confirm = Some(Confirm {
            kind: ConfirmKind::ResetAll,
            title: "Reset macro library".to_owned(),
            body: "All saved macros will be removed and the three sample macros restored. This cannot be undone."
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
                self.notify(ToastKind::Ok, "Sample macro library restored");
            }
            Err(err) => self.notify(ToastKind::Err, format!("Reset failed: {err}")),
        }
    }

    pub(crate) fn add_step(&mut self, step: Step) {
        let index = self.editor.selected_macro;
        let Some(mac) = self.store.macros.get_mut(index) else {
            return;
        };
        if mac.steps.len() >= MAX_STEPS {
            self.notify(
                ToastKind::Err,
                format!("Macro reached the {MAX_STEPS}-step limit."),
            );
            return;
        }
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
        if mac.steps.len() >= MAX_STEPS {
            self.notify(
                ToastKind::Err,
                format!("Macro reached the {MAX_STEPS}-step limit."),
            );
            return;
        }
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
        if self.applying {
            return;
        }
        self.save_dirty();
        self.applying = true;
        self.worker.apply(self.draft.clone());
    }

    /// Discard unapplied edits.
    pub(crate) fn revert_device(&mut self) {
        self.draft = self.device.config().clone();
        self.select_edit_stage(self.edit_stage);
    }

    /// Select a DPI stage to edit and sync `linked_dpi` to that stage's X/Y values.
    pub(crate) fn select_edit_stage(&mut self, index: usize) {
        let i = index.min(self.draft.stage_count.saturating_sub(1));
        self.edit_stage = i;
        let s = self.draft.stages[i];
        self.linked_dpi = s.x == s.y;
    }

    pub(crate) fn save_profile(&mut self) {
        if !self.device.loaded() {
            self.notify(
                ToastKind::Err,
                "Connect and wake the mouse before saving a profile.",
            );
            return;
        }
        let name = self.profile_name_buf.trim().to_owned();
        match self.profiles.save(&name, self.device.config().clone()) {
            Ok(_) => {
                self.profile_name_buf.clear();
                self.notify(ToastKind::Ok, format!("Saved profile {name}"));
            }
            Err(err) => self.notify(ToastKind::Err, format!("Could not save profile: {err}")),
        }
    }

    pub(crate) fn apply_profile(&mut self, index: usize) {
        if self.applying {
            return;
        }
        let Some(profile) = self.profiles.profiles.get(index).cloned() else {
            return;
        };
        self.draft = profile.config;
        self.select_edit_stage(self.draft.active_stage);
        if self.device.connected() {
            self.apply_device();
        } else {
            self.notify(
                ToastKind::Info,
                format!(
                    "Loaded profile {} into draft — connect the mouse to apply.",
                    profile.name
                ),
            );
        }
    }

    pub(crate) fn delete_profile(&mut self, index: usize) {
        match self.profiles.delete(index) {
            Ok(name) => self.notify(ToastKind::Ok, format!("Deleted profile {name}")),
            Err(err) => self.notify(ToastKind::Err, err),
        }
    }

    pub(crate) fn sync_tray_enabled(&mut self) {
        if self.settings.tray_icon && self.tray.is_none() {
            self.tray = TrayIcon::new(theme::LOGO_64);
            self.update_tray();
        } else if !self.settings.tray_icon && self.tray.is_some() {
            self.tray = None;
        }
    }

    fn update_tray(&mut self) {
        let Some(tray) = self.tray.as_mut() else {
            return;
        };
        let tip = if self.device.is_real() && self.device.connected() {
            format!(
                "Scorch · {}% ({})",
                self.device.battery().min(100),
                self.device.backend_label()
            )
        } else if self.device.is_real() {
            "Scorch · Offline".to_owned()
        } else {
            "Scorch · Simulated".to_owned()
        };
        tray.set_tooltip(&tip);

        // Only warn about low battery when running wirelessly on battery power.
        if !self.device.wireless {
            self.low_battery_warned = false;
        } else if self.device.is_real() && self.device.connected() && self.device.loaded() {
            let pct = self.device.battery();
            if pct <= 15 && !self.low_battery_warned {
                self.low_battery_warned = true;
                tray.notify_low_battery(pct);
            } else if pct >= 25 {
                self.low_battery_warned = false;
            }
        }
    }

    /// True when the draft differs from what the mouse holds.
    pub(crate) fn device_modified(&self) -> bool {
        &self.draft != self.device.config()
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
        let bytes = match read_limited(&path, compx::MAX_IMPORT_BYTES) {
            Ok(bytes) => bytes,
            Err(err) => {
                self.notify(ToastKind::Err, format!("Read failed: {err}"));
                return;
            }
        };
        let text = match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => {
                self.notify(ToastKind::Err, "File is not valid UTF-8 text");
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
            .add_filter("Compx macro", &["compx", "ini"])
            .set_title("Import Compx macro")
            .pick_file()
        else {
            return;
        };
        let data = match read_limited(&path, compx::MAX_IMPORT_BYTES) {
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
                                format!("Imported {loaded} · {steps} steps")
                            } else {
                                format!("Imported as {loaded} · {steps} steps")
                            },
                        );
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
            .add_filter("Compx macro", &["compx", "ini"])
            .set_file_name(format!("{}.compx", slug(&mac.name)))
            .set_title("Export Compx macro")
            .save_file()
        else {
            return;
        };
        let bytes = match compx::write(&mac) {
            Ok(bytes) => bytes,
            Err(err) => {
                self.notify(ToastKind::Err, format!("Export failed: {err}"));
                return;
            }
        };
        match std::fs::write(&path, bytes) {
            Ok(()) => self.notify(ToastKind::Ok, format!("Exported {}", path.display())),
            Err(err) => self.notify(ToastKind::Err, format!("Export failed: {err}")),
        }
    }

    pub(crate) fn export_all(&mut self) {
        self.save_dirty();
        let Some(dir) = rfd::FileDialog::new()
            .set_title("Export all macros as .ini")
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
    // Feedback & persistence
    // -----------------------------------------------------------------------

    pub(crate) fn notify(&mut self, kind: ToastKind, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            kind,
            at: Instant::now(),
        });
    }

    pub(crate) fn save_settings(&mut self) {
        let path = self.store.dir.join("settings.json");
        if let Ok(json) = serde_json::to_string_pretty(&self.settings)
            && let Err(err) = atomic_write(&path, json.as_bytes())
        {
            self.notify(ToastKind::Err, format!("Could not save settings: {err}"));
        }
    }

    // -----------------------------------------------------------------------
    // Background worker event pump (non-blocking)
    // -----------------------------------------------------------------------

    fn drain_worker(&mut self) {
        let mut updated = false;
        while let Some(event) = self.worker.try_recv() {
            updated = true;
            match event {
                WorkerEvent::Initial { state } => {
                    self.draft = state.config.clone();
                    let stage = state.dpi_index();
                    self.device = state;
                    self.select_edit_stage(stage);
                }
                WorkerEvent::Snapshot {
                    state,
                    switched_to_real,
                } => {
                    let before_cfg = self.device.config.clone();
                    if self.draft == before_cfg || switched_to_real {
                        self.draft = state.config.clone();
                    } else {
                        // Keep the user's edits, but follow the mouse's own
                        // DPI and polling buttons.
                        if self.draft.active_stage == before_cfg.active_stage {
                            self.draft.active_stage = state.config.active_stage;
                        }
                        if self.draft.polling == before_cfg.polling {
                            self.draft.polling = state.config.polling;
                        }
                    }
                    self.select_edit_stage(self.edit_stage);
                    if switched_to_real {
                        self.notify(
                            ToastKind::Ok,
                            format!("Connected via {}", state.backend_label()),
                        );
                    }
                    self.device = state;
                }
                WorkerEvent::Applied { state, result } => {
                    self.applying = false;
                    self.device = state;
                    match result {
                        Ok(()) => {
                            self.draft = self.device.config.clone();
                            self.select_edit_stage(self.edit_stage);
                            self.notify(ToastKind::Ok, "Settings saved to mouse");
                        }
                        Err(err) => {
                            // Keep the user's unsaved edits so they can fix or retry.
                            self.select_edit_stage(self.edit_stage);
                            self.notify(
                                ToastKind::Err,
                                format!("Could not save settings: {err}. Your edits were kept."),
                            );
                        }
                    }
                }
            }
        }
        if updated {
            self.update_tray();
        }
    }

    // -----------------------------------------------------------------------
    // Chrome
    // -----------------------------------------------------------------------

    fn sidebar(&mut self, root: &mut egui::Ui) {
        egui::Panel::left("sidebar")
            .exact_size(220.0)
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
                    theme::logo(ui, 24.0);
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Scorch")
                            .size(theme::T_SUB)
                            .color(theme::TEXT)
                            .strong(),
                    );
                });
                ui.add_space(20.0);

                ui.spacing_mut().item_spacing.y = 3.0;
                for page in [Page::Overview, Page::Dpi, Page::Buttons, Page::Advanced] {
                    self.nav(ui, page, None);
                }
                self.nav(ui, Page::Macros, Some(self.store.macros.len()));

                ui.add_space(10.0);
                theme::hairline(ui);
                ui.add_space(10.0);

                self.nav(ui, Page::Settings, None);
                self.nav(ui, Page::About, None);

                ui.add_space((ui.available_height() - 108.0).max(8.0));
                self.sidebar_device(ui);
            });
    }

    fn nav(&mut self, ui: &mut egui::Ui, page: Page, badge: Option<usize>) {
        if theme::nav_item(ui, page.icon(), page.label(), self.page == page, badge).clicked() {
            self.select_page(page);
        }
    }

    /// Compact device status pinned to the bottom of the sidebar.
    fn sidebar_device(&self, ui: &mut egui::Ui) {
        theme::hairline(ui);
        ui.add_space(12.0);
        let connected = self.device.connected();
        let real = self.device.is_real();
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.add(
                    egui::Label::new(
                        RichText::new(self.device.name())
                            .size(theme::T_SM)
                            .color(theme::TEXT),
                    )
                    .truncate(),
                )
                .on_hover_text(self.device.name());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    theme::dot(ui, if connected { theme::GREEN } else { theme::RED }, 6.0);
                    let state = match (real, connected) {
                        (true, true) => self.device.backend_label(),
                        (true, false) => "Offline",
                        (false, _) => "Simulated",
                    };
                    ui.label(RichText::new(state).size(theme::T_XS).color(theme::MUTED));
                });
                let width = ui.available_width() - 6.0;
                if connected {
                    let pct = self.device.battery().min(100);
                    ui.horizontal(|ui| {
                        theme::battery_bar(ui, pct, width - 42.0);
                        ui.label(
                            RichText::new(format!("{pct:>3}%"))
                                .font(theme::mono(theme::T_XS))
                                .color(theme::MID),
                        );
                    });
                } else {
                    ui.label(
                        RichText::new(if real {
                            "Move the mouse to wake it."
                        } else {
                            "Plug in receiver to connect."
                        })
                        .size(theme::T_XS)
                        .color(theme::FAINT),
                    );
                }
                ui.label(
                    RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .size(theme::T_XS)
                        .color(theme::FAINT),
                );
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
            .anchor(Align2::RIGHT_BOTTOM, vec2(-20.0, -20.0))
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
                            ui.label(
                                RichText::new(&toast.text)
                                    .size(theme::T_SM)
                                    .color(theme::TEXT),
                            );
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
                ui.label(
                    RichText::new(&confirm.body)
                        .size(theme::T_SM)
                        .color(theme::MID),
                );
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(theme::danger(confirm.confirm_label.clone()))
                        .clicked()
                    {
                        action = Some(confirm.kind);
                    }
                    if ui.add(theme::ghost("Cancel")).clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                    {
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
        let ctx = root.ctx().clone();
        self.fit_window(&ctx);
        self.drain_worker();
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            if self.page == Page::Macros && !self.store.macros.is_empty() {
                self.save_current(true);
            } else if matches!(self.page, Page::Dpi | Page::Buttons | Page::Advanced)
                && self.device_modified()
                && self.device.connected()
            {
                self.apply_device();
            }
        }

        self.sidebar(root);
        self.central(root);
        self.toast_ui(&ctx);
        self.confirm_dialog(&ctx);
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

/// Read at most `max_bytes` from `path` so malformed/huge files cannot exhaust memory.
fn read_limited(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let meta_len = file.metadata().map(|m| m.len()).unwrap_or(0);
    if meta_len > max_bytes {
        return Err(format!(
            "file is too large ({} KB; limit is {} KB)",
            meta_len / 1024,
            max_bytes / 1024
        ));
    }
    let mut buf = Vec::with_capacity((meta_len as usize).min(64 * 1024));
    file.take(max_bytes + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > max_bytes {
        return Err(format!("file exceeds {} KB limit", max_bytes / 1024));
    }
    Ok(buf)
}

fn load_settings(dir: &Path) -> Settings {
    let path = dir.join("settings.json");
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Preferred and smallest window size, in points (scale-independent).
const WINDOW_SIZE: [f32; 2] = [1280.0, 820.0];
const WINDOW_MIN: [f32; 2] = [940.0, 620.0];

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(WINDOW_MIN)
            .with_title("Scorch")
            .with_transparent(true)
            .with_icon(egui::IconData {
                rgba: theme::LOGO_64.to_vec(),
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
