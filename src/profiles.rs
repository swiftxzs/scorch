//! Local named mouse configuration profiles (`%LOCALAPPDATA%\Scorch\profiles\`).

use std::io::Read;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::macros::store::{atomic_write, slug};
use crate::mouse::MouseConfig;

/// Maximum profile JSON size accepted during reload (256 KiB).
const MAX_PROFILE_BYTES: u64 = 256 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub config: MouseConfig,
}

pub struct ProfileStore {
    pub dir: PathBuf,
    pub profiles: Vec<Profile>,
    pub warnings: Vec<String>,
}

impl ProfileStore {
    pub fn load(base_dir: &std::path::Path) -> Self {
        let dir = base_dir.join("profiles");
        let mut store = Self {
            dir,
            profiles: Vec::new(),
            warnings: Vec::new(),
        };
        store.reload();
        store
    }

    pub fn reload(&mut self) {
        self.profiles.clear();
        self.warnings.clear();
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let file_label = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string());
            let text = match read_profile_text(&path) {
                Ok(text) => text,
                Err(err) => {
                    self.warnings
                        .push(format!("profile {file_label} skipped: {err}"));
                    continue;
                }
            };
            match serde_json::from_str::<Profile>(&text) {
                Ok(profile) => match profile.config.validate() {
                    Ok(()) => self.profiles.push(profile),
                    Err(err) => self
                        .warnings
                        .push(format!("profile {file_label} has invalid settings: {err}")),
                },
                Err(err) => self
                    .warnings
                    .push(format!("profile {file_label} could not be parsed: {err}")),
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
        let name = self
            .profiles
            .get(index)
            .map(|p| p.name.clone())
            .ok_or_else(|| "profile index out of range".to_owned())?;
        if let Err(err) = std::fs::remove_file(self.file_for(&name))
            && err.kind() != std::io::ErrorKind::NotFound
        {
            return Err(format!("could not delete profile file: {err}"));
        }
        self.profiles.remove(index);
        Ok(name)
    }

    fn file_for(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{}.json", slug(name)))
    }
}

fn read_profile_text(path: &std::path::Path) -> Result<String, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let meta_len = file.metadata().map(|m| m.len()).unwrap_or(0);
    if meta_len > MAX_PROFILE_BYTES {
        return Err(format!("exceeds {} KB limit", MAX_PROFILE_BYTES / 1024));
    }
    let mut buf = Vec::with_capacity((meta_len as usize).min(16 * 1024));
    file.take(MAX_PROFILE_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > MAX_PROFILE_BYTES {
        return Err(format!("exceeds {} KB limit", MAX_PROFILE_BYTES / 1024));
    }
    String::from_utf8(buf).map_err(|_| "file is not valid UTF-8".to_owned())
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
        assert!(store.warnings.is_empty());

        let cfg = MouseConfig {
            polling: 4000,
            ..Default::default()
        };
        store.save("Gaming", cfg.clone()).unwrap();
        assert_eq!(store.profiles.len(), 1);
        assert_eq!(store.profiles[0].config.polling, 4000);

        // Corrupt JSON should surface a warning without dropping valid profiles.
        std::fs::write(store.dir.join("broken.json"), "{not valid json").unwrap();
        let reloaded = ProfileStore::load(&dir);
        assert_eq!(reloaded.profiles.len(), 1);
        assert_eq!(reloaded.profiles[0].name, "Gaming");
        assert_eq!(reloaded.profiles[0].config, cfg);
        assert_eq!(reloaded.warnings.len(), 1);

        store.delete(0).unwrap();
        assert!(store.profiles.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
