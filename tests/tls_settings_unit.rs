use std::sync::Mutex;

use tempfile::TempDir;
use tldr::config::Config;
use tldr::fetch::PageFetcher;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn set_or_remove(name: &str, value: Option<&str>) {
    match value {
        Some(value) => std::env::set_var(name, value),
        None => std::env::remove_var(name),
    }
}

fn config_from_env(cert: Option<&str>, allow_insecure: Option<&str>) -> Config {
    let _guard = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    set_or_remove("TLDR_CERT", cert);
    set_or_remove("TLDR_ALLOW_INSECURE", allow_insecure);
    let config = Config::from_env();
    std::env::remove_var("TLDR_CERT");
    std::env::remove_var("TLDR_ALLOW_INSECURE");
    config
}

// @AC-040 (BR-28): `TLDR_CERT=/path/to/ca.pem` records the custom CA bundle path that TLS verification uses.
// Compared through Debug so the test does not fix the type of `cert_path`.
#[test]
fn test_ac_040__unit__cert_env_sets_custom_ca_bundle_path() {
    let config = config_from_env(Some("/path/to/ca.pem"), None);
    assert_eq!(
        format!("{:?}", config.cert_path),
        format!("{:?}", Some("/path/to/ca.pem"))
    );
}

// @AC-039 (BR-28): `TLDR_ALLOW_INSECURE=1` turns insecure mode on; with it unset, insecure mode is off.
#[test]
fn test_ac_039__unit__allow_insecure_is_on_only_when_set_to_one() {
    let insecure = config_from_env(None, Some("1"));
    let zero = config_from_env(None, Some("0"));
    let default = config_from_env(None, None);
    assert!(insecure.allow_insecure);
    assert!(!zero.allow_insecure);
    assert!(!default.allow_insecure);
}

// @AC-040 (BR-28): a `TLDR_CERT` path that does not exist makes the TLS setup fail with an error.
#[test]
fn test_ac_040__unit__missing_cert_file_fails_with_error() {
    let dir = TempDir::new().expect("temp dir");
    let missing = dir.path().join("missing-ca.pem");
    let config = config_from_env(Some(missing.to_str().expect("utf-8 path")), None);
    assert!(PageFetcher::new(&config).is_err());
}

// @AC-040 (BR-28): a `TLDR_CERT` path that cannot be read as a CA bundle (here a directory) makes the TLS setup fail with an error.
#[test]
fn test_ac_040__unit__unreadable_cert_path_fails_with_error() {
    let dir = TempDir::new().expect("temp dir");
    let config = config_from_env(Some(dir.path().to_str().expect("utf-8 path")), None);
    assert!(PageFetcher::new(&config).is_err());
}

// @AC-040 (BR-28): with no `TLDR_CERT`, TLS setup uses the system default and succeeds.
#[test]
fn test_ac_040__unit__no_cert_uses_system_default() {
    let config = config_from_env(None, None);
    assert!(config.cert_path.is_none());
    assert!(PageFetcher::new(&config).is_ok());
}
