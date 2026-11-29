// Kept in its own test binary: the test mutates a process-wide environment variable.

use tempfile::TempDir;

use tldr::config::Config;
use tldr::fetch::PageFetcher;

/// @AC-040 — BR-28: a `TLDR_CERT` bundle that cannot be read is not silently replaced by the system
/// default, so the fetcher cannot be built from the config.
#[test]
fn test_ac_040__unreadable_custom_ca_bundle_fails_fetcher_construction() {
    let dir = TempDir::new().expect("temp dir");
    let missing_ca = dir.path().join("ca.pem");
    std::env::set_var("TLDR_CERT", missing_ca.display().to_string());
    let config = Config::from_env();

    assert!(
        PageFetcher::new(&config).is_err(),
        "fetcher was built although the custom CA bundle does not exist"
    );
}
