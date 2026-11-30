use tempfile::TempDir;
use tldr::config::Config;
use tldr::fetch::PageFetcher;

// @AC-040 (BR-28): `TLDR_CERT=/path/to/ca.pem` records the custom CA bundle path that TLS verification uses.
#[test]
fn test_ac_040__unit__cert_env_sets_custom_ca_bundle_path() {
    std::env::set_var("TLDR_CERT", "/path/to/ca.pem");
    let config = Config::from_env();
    std::env::remove_var("TLDR_CERT");
    assert_eq!(config.cert_path.as_deref(), Some("/path/to/ca.pem"));
}

// @AC-039 (BR-28): `TLDR_ALLOW_INSECURE=1` turns insecure mode on; with it unset, insecure mode is off.
#[test]
fn test_ac_039__unit__allow_insecure_is_on_only_when_set_to_one() {
    std::env::set_var("TLDR_ALLOW_INSECURE", "1");
    let insecure = Config::from_env();
    std::env::remove_var("TLDR_ALLOW_INSECURE");
    let default = Config::from_env();
    assert!(insecure.allow_insecure);
    assert!(!default.allow_insecure);
}

// @AC-040 (BR-28): a `TLDR_CERT` path that does not exist makes the TLS setup fail with an error.
#[test]
fn test_ac_040__unit__missing_cert_file_fails_with_error() {
    let dir = TempDir::new().expect("temp dir");
    let mut config = Config::from_env();
    config.cert_path = Some(dir.path().join("missing-ca.pem").display().to_string());
    assert!(PageFetcher::new(&config).is_err());
}

// @AC-040 (BR-28): a `TLDR_CERT` path that cannot be read as a CA bundle (here a directory) makes the TLS setup fail with an error.
#[test]
fn test_ac_040__unit__unreadable_cert_path_fails_with_error() {
    let dir = TempDir::new().expect("temp dir");
    let mut config = Config::from_env();
    config.cert_path = Some(dir.path().display().to_string());
    assert!(PageFetcher::new(&config).is_err());
}

// @AC-040 (BR-28): with no `TLDR_CERT`, TLS setup uses the system default and succeeds.
#[test]
fn test_ac_040__unit__no_cert_uses_system_default() {
    let mut config = Config::from_env();
    config.cert_path = None;
    assert!(PageFetcher::new(&config).is_ok());
}
