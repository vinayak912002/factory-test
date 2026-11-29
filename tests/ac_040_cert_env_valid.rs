// Kept in its own test binary: the test mutates a process-wide environment variable.

use tempfile::TempDir;

use tldr::config::Config;
use tldr::fetch::PageFetcher;

const CA_PEM: &[u8] = include_bytes!("fixtures/ca.pem");

/// @AC-040 — BR-28: a `TLDR_CERT` naming a valid PEM CA bundle is read by the config, and the
/// fetcher is built with it.
#[test]
fn test_ac_040__valid_custom_ca_bundle_fetcher_builds_from_config() {
    let dir = TempDir::new().expect("temp dir");
    let ca = dir.path().join("ca.pem");
    std::fs::write(&ca, CA_PEM).expect("write CA bundle");
    std::env::set_var("TLDR_CERT", ca.display().to_string());
    let config = Config::from_env();

    assert!(
        PageFetcher::new(&config).is_ok(),
        "fetcher failed to build with a valid custom CA bundle"
    );
}
