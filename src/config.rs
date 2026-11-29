use std::env;
use std::process;

use anyhow::{bail, Context};

const DEFAULT_CACHE_ENABLED: i64 = 1;
const DEFAULT_CACHE_MAX_AGE: u64 = 168;
const DEFAULT_PAGES_SOURCE: &str = "https://raw.githubusercontent.com/tldr-pages/tldr/main/pages";
const DEFAULT_DOWNLOAD_CACHE: &str =
    "https://github.com/tldr-pages/tldr/releases/latest/download/tldr.zip";
const DEFAULT_NETWORK_ENABLED: i64 = 1;

#[derive(Debug, Clone)]
pub struct Config {
    pub use_cache: bool,
    pub max_cache_age: u64,
    pub pages_source: String,
    pub download_cache: String,
    pub allow_insecure: bool,
    pub cert_path: Option<String>,
    pub network_enabled: bool,
}

impl Config {
    pub fn from_env() -> Self {
        Config {
            use_cache: int_var("TLDR_CACHE_ENABLED", DEFAULT_CACHE_ENABLED) > 0,
            max_cache_age: uint_var("TLDR_CACHE_MAX_AGE", DEFAULT_CACHE_MAX_AGE),
            pages_source: env_var("TLDR_PAGES_SOURCE_LOCATION")
                .unwrap_or_else(|| DEFAULT_PAGES_SOURCE.to_string())
                .trim_end_matches('/')
                .to_string(),
            download_cache: env_var("TLDR_DOWNLOAD_CACHE_LOCATION")
                .unwrap_or_else(|| DEFAULT_DOWNLOAD_CACHE.to_string()),
            allow_insecure: env_var("TLDR_ALLOW_INSECURE").as_deref() == Some("1"),
            cert_path: env_var("TLDR_CERT"),
            network_enabled: int_var("TLDR_NETWORK_ENABLED", DEFAULT_NETWORK_ENABLED) > 0,
        }
    }

    pub fn ssl_context(&self) -> anyhow::Result<Vec<reqwest::Certificate>> {
        let Some(path) = &self.cert_path else {
            return Ok(Vec::new());
        };
        let pem = std::fs::read(path)
            .with_context(|| format!("failed to read TLDR_CERT bundle {path}"))?;
        let certs = reqwest::Certificate::from_pem_bundle(&pem)
            .with_context(|| format!("failed to parse TLDR_CERT bundle {path}"))?;
        if certs.is_empty() {
            bail!("TLDR_CERT bundle {path} contains no certificates");
        }
        Ok(certs)
    }
}

fn env_var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn int_var(name: &str, default: i64) -> i64 {
    match env_var(name) {
        Some(value) => value.trim().parse().unwrap_or_else(|_| fail(name, &value)),
        None => default,
    }
}

fn uint_var(name: &str, default: u64) -> u64 {
    match env_var(name) {
        Some(value) => value.trim().parse().unwrap_or_else(|_| fail(name, &value)),
        None => default,
    }
}

fn fail<T>(name: &str, value: &str) -> T {
    eprintln!("error: {name} must be a whole number, got '{value}'");
    process::exit(1);
}
