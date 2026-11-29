mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use tldr::config::Config;
use tldr::fetch::PageFetcher;

use common::{isolate, LS_BODY};

/// @AC-040 — BR-28: a `TLDR_CERT` bundle that cannot be read is not silently replaced by the system
/// default, so the fetcher cannot be built from the config.
#[test]
fn test_ac_040__unreadable_custom_ca_bundle_fails_fetcher_construction() {
    let dir = TempDir::new().expect("temp dir");
    let missing_ca = dir.path().join("ca.pem");
    let config = Config {
        use_cache: true,
        max_cache_age: 168,
        pages_source: "https://pages.example".to_string(),
        download_cache: "https://downloads.example/tldr.zip".to_string(),
        allow_insecure: false,
        cert_path: Some(missing_ca.display().to_string()),
        network_enabled: true,
    };

    assert!(
        PageFetcher::new(&config).is_err(),
        "fetcher was built although the custom CA bundle does not exist"
    );
}

/// @AC-040 — BR-28: when `TLDR_CERT` names an unreadable bundle, `tldr ls` fails and does not render
/// the page over the system-default verification.
#[test]
fn test_ac_040__run_with_unreadable_custom_ca_bundle_does_not_render_page() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .expect(0)
        .create();
    let cache = TempDir::new().expect("temp cache");
    let dir = TempDir::new().expect("temp dir");
    let missing_ca = dir.path().join("ca.pem");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("TLDR_CERT", missing_ca.display().to_string())
        .arg("ls")
        .assert()
        .failure()
        .stdout(predicate::str::contains("List directory contents.").not());

    page.assert();
}
