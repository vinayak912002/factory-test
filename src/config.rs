const DEFAULT_MAX_CACHE_AGE: u64 = 168;
const DEFAULT_PAGES_SOURCE: &str = "https://raw.githubusercontent.com/tldr-pages/tldr/main/pages";
const DEFAULT_DOWNLOAD_CACHE: &str =
    "https://github.com/tldr-pages/tldr/releases/latest/download/tldr.zip";

pub struct Config {
    pub use_cache: bool,
    pub max_cache_age: u64,
    pub pages_source: String,
    pub download_cache: String,
    pub network_enabled: bool,
    pub cert_path: Option<String>,
    pub allow_insecure: bool,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            use_cache: env_flag_enabled("TLDR_CACHE_ENABLED"),
            max_cache_age: std::env::var("TLDR_CACHE_MAX_AGE")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(DEFAULT_MAX_CACHE_AGE),
            pages_source: std::env::var("TLDR_PAGES_SOURCE_LOCATION")
                .unwrap_or_else(|_| DEFAULT_PAGES_SOURCE.to_string())
                .trim_end_matches('/')
                .to_string(),
            download_cache: std::env::var("TLDR_DOWNLOAD_CACHE_LOCATION")
                .unwrap_or_else(|_| DEFAULT_DOWNLOAD_CACHE.to_string()),
            network_enabled: env_flag_enabled("TLDR_NETWORK_ENABLED"),
            cert_path: std::env::var("TLDR_CERT").ok(),
            allow_insecure: std::env::var("TLDR_ALLOW_INSECURE").as_deref() == Ok("1"),
        }
    }
}

fn env_flag_enabled(name: &str) -> bool {
    match std::env::var(name) {
        Ok(value) => value.parse::<i64>().map_or(true, |number| number > 0),
        Err(_) => true,
    }
}
