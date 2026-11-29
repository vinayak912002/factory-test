mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

const CA_PEM: &[u8] = include_bytes!("fixtures/ca.pem");

/// @AC-040 — BR-28: when `TLDR_CERT` names a valid PEM CA bundle, `tldr ls` uses it and renders the
/// page from the source.
#[test]
fn test_ac_040__valid_custom_ca_bundle_renders_page() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");
    let dir = TempDir::new().expect("temp dir");
    let ca = dir.path().join("ca.pem");
    std::fs::write(&ca, CA_PEM).expect("write CA bundle");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("TLDR_CERT", ca.display().to_string())
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."));

    page.assert();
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
