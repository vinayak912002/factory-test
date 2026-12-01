use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

use crate::config::Config;

fn is_plain_name(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(parts.next(), Some(Component::Normal(_))) && parts.next().is_none()
}

fn pages_dir_name(language: &str) -> String {
    if language == "en" {
        "pages".to_string()
    } else {
        format!("pages.{language}")
    }
}

pub struct LocalCache {
    /// `None` when no user cache directory can be found (no `XDG_CACHE_HOME`, no `HOME`,
    /// and no home directory for the user): nothing is read, stored, listed, or cleared,
    /// and pages are still fetched and shown (BR-36).
    root: Option<PathBuf>,
    enabled: bool,
    system: bool,
}

impl LocalCache {
    pub fn new(config: &Config) -> Self {
        let cache_home = match std::env::var_os("XDG_CACHE_HOME") {
            Some(dir) => Some(PathBuf::from(dir)),
            None => match std::env::var_os("HOME") {
                Some(home) => Some(PathBuf::from(home).join(".cache")),
                None => dirs::home_dir().map(|home| home.join(".cache")),
            },
        };
        Self {
            root: cache_home.map(|dir| dir.join("tldr")),
            enabled: config.use_cache,
            system: false,
        }
    }

    /// Whether this cache has a directory to read and store pages in.
    pub fn has_dir(&self) -> bool {
        self.root.is_some()
    }

    fn pages_dir(&self, language: &str) -> Option<PathBuf> {
        self.root
            .as_ref()
            .map(|root| root.join(pages_dir_name(language)))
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
            root: Some(root),
            enabled: true,
            system: true,
        })
    }

    /// The page's file in this cache, or `None` when there is no cache directory.
    pub fn page_path(&self, command: &str, platform: &str, language: &str) -> Option<PathBuf> {
        self.pages_dir(language)
            .map(|dir| dir.join(platform).join(format!("{command}.md")))
    }

    pub fn list_commands(&self, platforms: &[String], languages: &[String]) -> Vec<String> {
        let mut names = BTreeSet::new();
        for language in languages {
            for platform in platforms {
                if !is_plain_name(language) || !is_plain_name(platform) {
                    continue;
                }
                let Some(dir) = self.pages_dir(language) else {
                    return Vec::new();
                };
                let Ok(entries) = fs::read_dir(dir.join(platform)) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    let is_page = path.is_file() && path.extension().is_some_and(|ext| ext == "md");
                    if let Some(stem) = path.file_stem().filter(|_| is_page) {
                        names.insert(stem.to_string_lossy().into_owned());
                    }
                }
            }
        }
        names.into_iter().collect()
    }

    pub fn clear(&self, languages: &[String]) -> anyhow::Result<()> {
        for language in languages {
            let Some(dir) = self.pages_dir(language) else {
                return Ok(());
            };
            match fs::remove_dir_all(dir) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(())
    }

    fn safe_page_path(&self, command: &str, platform: &str, language: &str) -> Option<PathBuf> {
        if ![command, platform, language]
            .iter()
            .all(|name| is_plain_name(name))
        {
            return None;
        }
        self.page_path(command, platform, language)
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
        let Some(path) = self.safe_page_path(command, platform, language) else {
            return false;
        };
        let Ok(modified) = fs::metadata(path).and_then(|meta| meta.modified()) else {
            return false;
        };
        let Ok(age) = SystemTime::now().duration_since(modified) else {
            return false;
        };
        age.as_secs() / 3600 < max_age_hours
    }

    pub fn load_page(&self, command: &str, platform: &str, language: &str) -> Option<Vec<u8>> {
        if !self.enabled {
            return None;
        }
        let path = self.safe_page_path(command, platform, language)?;
        let bytes = fs::read(path).ok()?;
        if bytes.is_empty() || std::str::from_utf8(&bytes).is_err() {
            return None;
        }
        Some(bytes)
    }

    pub fn store_bundle(&self, pages: &[(String, String, Vec<u8>)], language: &str) {
        for (platform, command, bytes) in pages {
            self.store_page(bytes, command, platform, language);
        }
    }

    pub fn store_page(&self, page: &[u8], command: &str, platform: &str, language: &str) {
        if !self.enabled || self.system {
            return;
        }
        let Some(path) = self.safe_page_path(command, platform, language) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&path, page);
    }
}
