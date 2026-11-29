use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::Context;

use crate::config::Config;

const SYSTEM_CACHE_FALLBACK: &str = "/usr/share/tldr";

pub struct LocalCache {
    root: PathBuf,
    use_cache: bool,
    system: bool,
}

impl LocalCache {
    pub fn new(config: &Config) -> Self {
        let root = non_empty_var("XDG_CACHE_HOME")
            .map(|dir| PathBuf::from(dir).join("tldr"))
            .or_else(|| non_empty_var("HOME").map(|home| Path::new(&home).join(".cache/tldr")))
            .unwrap_or_else(|| {
                dirs::home_dir()
                    .expect("home directory")
                    .join(".cache/tldr")
            });
        LocalCache {
            root,
            use_cache: config.use_cache,
            system: false,
        }
    }

    pub fn system_cache() -> Option<Self> {
        let data_dirs = non_empty_var("XDG_DATA_DIRS").unwrap_or_default();
        let root = data_dirs
            .split(':')
            .filter(|entry| !entry.is_empty())
            .map(|entry| Path::new(entry).join("tldr"))
            .find(|dir| dir.is_dir())
            .or_else(|| {
                let fallback = PathBuf::from(SYSTEM_CACHE_FALLBACK);
                fallback.is_dir().then_some(fallback)
            })?;
        Some(LocalCache {
            root,
            use_cache: Config::from_env().use_cache,
            system: true,
        })
    }

    pub fn page_path(&self, command: &str, platform: &str, language: &str) -> PathBuf {
        let command = path_segment(command);
        let platform = path_segment(platform);
        self.pages_dir(language)
            .join(platform)
            .join(format!("{command}.md"))
    }

    fn pages_dir(&self, language: &str) -> PathBuf {
        let language = path_segment(language);
        if language == "en" {
            self.root.join("pages")
        } else {
            self.root.join(format!("pages.{language}"))
        }
    }

    pub fn list_commands(&self, platforms: &[String], languages: &[String]) -> Vec<String> {
        let mut names = BTreeSet::new();
        for language in languages {
            let pages = self.pages_dir(language);
            for platform in platforms {
                let Ok(entries) = fs::read_dir(pages.join(path_segment(platform))) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_file()
                        || path.extension().and_then(|ext| ext.to_str()) != Some("md")
                    {
                        continue;
                    }
                    if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
                        names.insert(stem.to_string());
                    }
                }
            }
        }
        names.into_iter().collect()
    }

    pub fn clear(&self, languages: &[String]) -> anyhow::Result<()> {
        for language in languages {
            let dir = self.pages_dir(language);
            match fs::remove_dir_all(&dir) {
                Ok(()) => {}
                Err(err) if err.kind() == io::ErrorKind::NotFound => {}
                Err(err) => {
                    return Err(err).with_context(|| format!("failed to clear '{}'", dir.display()))
                }
            }
        }
        Ok(())
    }

    pub fn load_page(&self, command: &str, platform: &str, language: &str) -> Option<Vec<u8>> {
        if !self.use_cache {
            return None;
        }
        fs::read(self.page_path(command, platform, language)).ok()
    }

    pub fn store_page(&self, page: &[u8], command: &str, platform: &str, language: &str) {
        if !self.use_cache || self.system {
            return;
        }
        let path = self.page_path(command, platform, language);
        let Some(parent) = path.parent() else {
            return;
        };
        if fs::create_dir_all(parent).is_ok() {
            let _ = fs::write(&path, page);
        }
    }

    pub fn store_bundle(&self, language: &str, pages: &[(String, String, Vec<u8>)]) {
        for (platform, command, bytes) in pages {
            self.store_page(bytes, command, platform, language);
        }
    }

    pub fn is_fresh(
        &self,
        command: &str,
        platform: &str,
        language: &str,
        max_age_hours: u64,
    ) -> bool {
        if !self.use_cache {
            return false;
        }
        if self.system {
            return true;
        }
        let path = self.page_path(command, platform, language);
        let Ok(modified) = fs::metadata(&path).and_then(|meta| meta.modified()) else {
            return false;
        };
        let Ok(age) = SystemTime::now().duration_since(modified) else {
            return false;
        };
        age < Duration::from_secs(max_age_hours * 3600)
    }
}

fn path_segment(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | '\0') {
                '_'
            } else {
                c
            }
        })
        .collect();
    if cleaned == "." || cleaned == ".." {
        "_".repeat(cleaned.len())
    } else {
        cleaned
    }
}

fn non_empty_var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}
