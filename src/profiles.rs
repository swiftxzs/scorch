//! Local named mouse configuration profiles (`%LOCALAPPDATA%\Scorch\profiles\`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::macros::store::{atomic_write, slug};
use crate::mouse::MouseConfig;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub config: MouseConfig,
}

pub struct ProfileStore {
    pub dir: PathBuf,
    pub profiles: Vec<Profile>,
}

impl ProfileStore {
    pub fn load(base_dir: &std::path::Path) -> Self {
        let dir = base_dir.join("profiles");
        let mut store = Self {
            dir,
            profiles: Vec::new(),
        };
        store.reload();
        store
    }

    pub fn reload(&mut self) {
        self.profiles.clear();
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&path)
                && let Ok(profile) = serde_json::from_str::<Profile>(&text)
                && profile.config.validate().is_ok()
            {
                self.profiles.push(profile);
            }
        }
        self.profiles.sort_by_key(|a| a.name.to_lowercase());
    }

    pub fn save(&mut self, name: &str, config: MouseConfig) -> Result<usize, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("profile name cannot be empty".to_owned());
        }
        if name.chars().count() > 48 {
            return Err("profile name is limited to 48 characters".to_owned());
        }
        config.validate()?;
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;

        let new_slug = slug(name);
        let profile = Profile {
            name: name.to_owned(),
            config,
        };
        let json = serde_json::to_string_pretty(&profile).map_err(|e| e.to_string())?;
        atomic_write(&self.file_for(name), json.as_bytes())?;

        if let Some(pos) = self.profiles.iter().position(|p| {
            p.name.eq_ignore_ascii_case(name) || slug(&p.name).eq_ignore_ascii_case(&new_slug)
        }) {
            self.profiles[pos] = profile;
            Ok(pos)
        } else {
            self.profiles.push(profile);
            self.profiles.sort_by_key(|a| a.name.to_lowercase());
            let pos = self
                .profiles
                .iter()
                .position(|p| p.name.eq_ignore_ascii_case(name))
                .unwrap_or(0);
            Ok(pos)
        }
    }

    pub fn delete(&mut self, index: usize) -> Result<String, String> {
        if index >= self.profiles.len() {
            return Err("profile index out of range".to_owned());
        }
        let removed = self.profiles.remove(index);
        let _ = std::fs::remove_file(self.file_for(&removed.name));
        Ok(removed.name)
    }

    fn file_for(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{}.json", slug(name)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_profiles() {
        let dir = std::env::temp_dir().join(format!("scorch_prof_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut store = ProfileStore::load(&dir);
        assert!(store.profiles.is_empty());

        let cfg = MouseConfig {
            polling: 4000,
            ..Default::default()
        };
        store.save("Gaming", cfg.clone()).unwrap();
        assert_eq!(store.profiles.len(), 1);
        assert_eq!(store.profiles[0].config.polling, 4000);

        let reloaded = ProfileStore::load(&dir);
        assert_eq!(reloaded.profiles.len(), 1);
        assert_eq!(reloaded.profiles[0].name, "Gaming");
        assert_eq!(reloaded.profiles[0].config, cfg);

        store.delete(0).unwrap();
        assert!(store.profiles.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
