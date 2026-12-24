//! Local macro library. The original keeps a `ListMain` catalog plus one
//! `<name>.ini` file per macro; the replica mirrors that with `catalog.json`
//! and the same line-format `.ini` files.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::ini;
use super::model::{HeaderMode, MacroDoc, Step};

const APP_DIR: &str = "Scorch";
/// Folder used before the rename; moved to `APP_DIR` on first start.
const OLD_APP_DIR: &str = "IGNIX Xtreme Replica";

#[derive(Default, Serialize, Deserialize)]
struct Catalog {
    macros: Vec<String>,
}

pub struct MacroStore {
    pub dir: PathBuf,
    pub macros: Vec<MacroDoc>,
    pub warnings: Vec<String>,
}

impl MacroStore {
    pub fn load_or_seed() -> Self {
        let dir = data_dir();
        let mut store = Self {
            dir,
            macros: Vec::new(),
            warnings: Vec::new(),
        };
        if let Err(err) = std::fs::create_dir_all(&store.dir) {
            store
                .warnings
                .push(format!("could not create {}: {err}", store.dir.display()));
            store.macros = demo_macros();
            return store;
        }
        store.reload();
        let catalog_exists = store.dir.join("catalog.json").exists();
        if store.macros.is_empty() && store.warnings.is_empty() && !catalog_exists {
            store.macros = demo_macros();
            if let Err(err) = store.save_all() {
                store.warnings.push(format!("could not seed macros: {err}"));
            }
        }
        store
    }

    pub fn reload(&mut self) {
        self.macros.clear();
        self.warnings.clear();
        let catalog_path = self.dir.join("catalog.json");
        let Ok(text) = std::fs::read_to_string(&catalog_path) else {
            return;
        };
        let catalog: Catalog = match serde_json::from_str(&text) {
            Ok(catalog) => catalog,
            Err(err) => {
                self.warnings
                    .push(format!("catalog.json could not be parsed: {err}"));
                return;
            }
        };
        for name in catalog.macros {
            let path = self.file_for(&name);
            match std::fs::read_to_string(&path) {
                Ok(text) => match ini::parse(&name, &text) {
                    Ok(mac) => self.macros.push(mac),
                    Err(err) => self.warnings.push(format!("{}: {err}", path.display())),
                },
                Err(err) => self
                    .warnings
                    .push(format!("missing macro file {}: {err}", path.display())),
            }
        }
    }

    pub fn save_all(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        for mac in &self.macros {
            self.write_macro_file(mac)?;
        }
        self.write_catalog()
    }

    pub fn save_macro(&self, index: usize) -> Result<(), String> {
        let mac = self
            .macros
            .get(index)
            .ok_or_else(|| format!("no macro at index {index}"))?;
        self.write_macro_file(mac)?;
        self.write_catalog()
    }

    pub fn add(&mut self, mut mac: MacroDoc) -> Result<usize, String> {
        mac.name = self.unique_name(&mac.name);
        self.write_macro_file(&mac)?;
        let mut names: Vec<String> = self.macros.iter().map(|m| m.name.clone()).collect();
        names.push(mac.name.clone());
        if let Err(err) = self.write_catalog_names(&names) {
            let _ = std::fs::remove_file(self.file_for(&mac.name));
            return Err(err);
        }
        self.macros.push(mac);
        Ok(self.macros.len() - 1)
    }

    pub fn rename(&mut self, index: usize, new_name: &str) -> Result<(), String> {
        let new_name = new_name.trim();
        if new_name.is_empty() {
            return Err("macro name cannot be empty".to_owned());
        }
        if new_name.chars().count() > 64 {
            return Err("macro name is limited to 64 characters".to_owned());
        }
        let new_slug = slug(new_name);
        if self.macros.iter().enumerate().any(|(i, m)| {
            i != index
                && (m.name.eq_ignore_ascii_case(new_name)
                    || slug(&m.name).eq_ignore_ascii_case(&new_slug))
        }) {
            return Err(format!("a macro named {new_name:?} already exists"));
        }
        let old_mac = self
            .macros
            .get(index)
            .ok_or_else(|| "macro index out of range".to_owned())?;
        let old_path = self.file_for(&old_mac.name);
        let new_path = self.file_for(new_name);
        let mut updated = old_mac.clone();
        updated.name = new_name.to_owned();
        let rendered = ini::render(&updated);
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        atomic_write(&new_path, rendered.as_bytes())?;

        let mut names: Vec<String> = self.macros.iter().map(|m| m.name.clone()).collect();
        names[index] = new_name.to_owned();
        if let Err(err) = self.write_catalog_names(&names) {
            if old_path != new_path {
                let _ = std::fs::remove_file(&new_path);
            }
            return Err(err);
        }

        self.macros[index].name = new_name.to_owned();
        if old_path != new_path {
            let _ = std::fs::remove_file(old_path);
        }
        Ok(())
    }

    pub fn delete(&mut self, index: usize) -> Result<(), String> {
        if index >= self.macros.len() {
            return Err("macro index out of range".to_owned());
        }
        let names: Vec<String> = self
            .macros
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != index)
            .map(|(_, m)| m.name.clone())
            .collect();
        self.write_catalog_names(&names)?;
        let mac = self.macros.remove(index);
        if let Err(err) = std::fs::remove_file(self.file_for(&mac.name))
            && err.kind() != std::io::ErrorKind::NotFound
        {
            return Err(err.to_string());
        }
        Ok(())
    }

    pub fn reset_to_demos(&mut self) -> Result<(), String> {
        for mac in &self.macros {
            let _ = std::fs::remove_file(self.file_for(&mac.name));
        }
        let _ = std::fs::remove_file(self.dir.join("catalog.json"));
        self.macros = demo_macros();
        self.save_all()
    }

    pub fn unique_name(&self, base: &str) -> String {
        let base = base.trim();
        let base = if base.is_empty() { "New Macro" } else { base };
        let conflicts = |candidate: &str| {
            let cand_slug = slug(candidate);
            self.macros.iter().any(|m| {
                m.name.eq_ignore_ascii_case(candidate)
                    || slug(&m.name).eq_ignore_ascii_case(&cand_slug)
            })
        };
        if !conflicts(base) {
            return base.to_owned();
        }
        for n in 2u32.. {
            let candidate = format!("{base} {n}");
            if !conflicts(&candidate) {
                return candidate;
            }
        }
        unreachable!()
    }

    pub fn file_for(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{}.ini", slug(name)))
    }

    pub fn export_all_to(&self, dir: &Path) -> Result<usize, String> {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        for mac in &self.macros {
            let path = dir.join(format!("{}.ini", slug(&mac.name)));
            std::fs::write(&path, ini::render(mac)).map_err(|e| e.to_string())?;
        }
        Ok(self.macros.len())
    }

    fn write_macro_file(&self, mac: &MacroDoc) -> Result<(), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let path = self.file_for(&mac.name);
        atomic_write(&path, ini::render(mac).as_bytes())
    }

    fn write_catalog(&self) -> Result<(), String> {
        let names: Vec<String> = self.macros.iter().map(|m| m.name.clone()).collect();
        self.write_catalog_names(&names)
    }

    fn write_catalog_names(&self, names: &[String]) -> Result<(), String> {
        let catalog = Catalog {
            macros: names.to_vec(),
        };
        let json = serde_json::to_string_pretty(&catalog).map_err(|e| e.to_string())?;
        atomic_write(&self.dir.join("catalog.json"), json.as_bytes())
    }
}

/// Write to a temporary sibling file and atomically replace `path`.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut tmp_name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    tmp_name.push(".tmp");
    let tmp = path.with_file_name(tmp_name);
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

pub fn data_dir() -> PathBuf {
    if let Some(base) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(base);
        let dir = base.join(APP_DIR);
        let old = base.join(OLD_APP_DIR);
        if !dir.exists() && old.is_dir() {
            // Keep the user's macros and settings across the rename.
            let _ = std::fs::rename(&old, &dir);
        }
        dir
    } else {
        PathBuf::from(".scorch")
    }
}

pub fn slug(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    let out = out
        .trim_start()
        .trim_end_matches(|c: char| c.is_whitespace() || c == '.');
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let stem = out.split('.').next().unwrap_or(out).trim();
    if out.is_empty() {
        "macro".to_owned()
    } else if reserved.iter().any(|r| r.eq_ignore_ascii_case(stem)) {
        format!("_{out}")
    } else {
        out.to_owned()
    }
}

fn demo_macros() -> Vec<MacroDoc> {
    let mut burst = MacroDoc::new("FPS Burst");
    burst.header = HeaderMode::Toggle;
    burst.steps = vec![
        Step::delay(90),
        Step {
            kind: super::model::StepKind::Key,
            key: "1".into(),
            hold_ms: 32,
            flag: false,
        },
        Step::delay(60),
        Step {
            kind: super::model::StepKind::Key,
            key: "1".into(),
            hold_ms: 32,
            flag: true,
        },
        Step::delay(140),
        Step {
            kind: super::model::StepKind::Key,
            key: "2".into(),
            hold_ms: 35,
            flag: false,
        },
    ];

    let mut reload = MacroDoc::new("Reload Cancel");
    reload.header = HeaderMode::Hold;
    reload.steps = vec![
        Step::delay(150),
        Step {
            kind: super::model::StepKind::Key,
            key: "R".into(),
            hold_ms: 40,
            flag: false,
        },
        Step::delay(420),
        Step {
            kind: super::model::StepKind::Key,
            key: "R".into(),
            hold_ms: 40,
            flag: true,
        },
    ];

    let mut ping = MacroDoc::new("Text Ping");
    ping.header = HeaderMode::Default;
    ping.steps = vec![
        Step::delay(120),
        Step {
            kind: super::model::StepKind::Key,
            key: "Enter".into(),
            hold_ms: 30,
            flag: false,
        },
        Step::delay(80),
        Step {
            kind: super::model::StepKind::Key,
            key: "LShift".into(),
            hold_ms: 45,
            flag: false,
        },
        Step::delay(40),
        Step {
            kind: super::model::StepKind::Key,
            key: "Y".into(),
            hold_ms: 30,
            flag: false,
        },
    ];

    vec![burst, reload, ping]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_safe() {
        assert_eq!(slug("FPS Burst"), "FPS Burst");
        assert_eq!(slug("a/b:c"), "a_b_c");
        assert_eq!(slug("CON"), "_CON");
        assert_eq!(slug("CON.test"), "_CON.test");
        assert_eq!(slug("CON .test"), "_CON .test");
        assert_eq!(slug("foo . . "), "foo");
        assert_eq!(slug(".."), "macro");
        assert_eq!(slug(" . . "), "macro");
    }

    #[test]
    fn unique_names() {
        let store = MacroStore {
            dir: PathBuf::new(),
            macros: vec![MacroDoc::new("Alpha"), MacroDoc::new("a/b")],
            warnings: vec![],
        };
        assert_eq!(store.unique_name("Beta"), "Beta");
        assert_eq!(store.unique_name("Alpha"), "Alpha 2");
        assert_eq!(store.unique_name("a:b"), "a:b 2");

        // Never collides even when > 200 numbered macros already exist.
        let mut many = vec![MacroDoc::new("Spam"), MacroDoc::new("Spam copy")];
        for n in 2..=205 {
            many.push(MacroDoc::new(format!("Spam {n}")));
        }
        let store = MacroStore {
            dir: PathBuf::new(),
            macros: many,
            warnings: vec![],
        };
        assert_eq!(store.unique_name("Spam"), "Spam 206");
    }
}
