use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use crate::config::Config;

pub struct LocalCache {
    root: PathBuf,
    enabled: bool,
    system: bool,
}

impl LocalCache {
    pub fn new(config: &Config) -> Self {
        let cache_home = match std::env::var_os("XDG_CACHE_HOME") {
            Some(dir) => PathBuf::from(dir),
            None => match std::env::var_os("HOME") {
                Some(home) => PathBuf::from(home).join(".cache"),
                None => dirs::home_dir()
                    .expect("a home directory is required for the user cache")
                    .join(".cache"),
            },
        };
        Self {
            root: cache_home.join("tldr"),
            enabled: config.use_cache,
            system: false,
        }
    }

    pub fn system_cache() -> Option<Self> {
        let data_dirs = std::env::var_os("XDG_DATA_DIRS").unwrap_or_default();
        let root = std::env::split_paths(&data_dirs)
            .filter(|entry| entry.is_absolute())
            .map(|entry| entry.join("tldr"))
            .find(|dir| dir.is_dir())
            .or_else(|| {
                let usr = PathBuf::from("/usr/share/tldr");
                usr.is_dir().then_some(usr)
            })?;
        Some(Self {
            root,
            enabled: true,
            system: true,
        })
    }

    pub fn page_path(&self, command: &str, platform: &str, language: &str) -> PathBuf {
        let pages_dir = if language == "en" {
            "pages".to_string()
        } else {
            format!("pages.{language}")
        };
        self.root
            .join(pages_dir)
            .join(platform)
            .join(format!("{command}.md"))
    }

    pub fn is_fresh(
        &self,
        command: &str,
        platform: &str,
        language: &str,
        max_age_hours: u64,
    ) -> bool {
        if self.system {
            return true;
        }
        let path = self.page_path(command, platform, language);
        let Ok(modified) = fs::metadata(path).and_then(|meta| meta.modified()) else {
            return false;
        };
        let Ok(age) = SystemTime::now().duration_since(modified) else {
            return false;
        };
        age < Duration::from_secs(max_age_hours * 3600)
    }

    pub fn load_page(&self, command: &str, platform: &str, language: &str) -> Option<Vec<u8>> {
        if !self.enabled {
            return None;
        }
        let bytes = fs::read(self.page_path(command, platform, language)).ok()?;
        if bytes.is_empty() || std::str::from_utf8(&bytes).is_err() {
            return None;
        }
        Some(bytes)
    }

    pub fn store_page(&self, page: &[u8], command: &str, platform: &str, language: &str) {
        if !self.enabled || self.system {
            return;
        }
        let path = self.page_path(command, platform, language);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&path, page);
    }
}
