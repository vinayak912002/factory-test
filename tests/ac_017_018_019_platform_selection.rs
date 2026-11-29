mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;
use tldr::platform::detect_platform;

use common::{isolate, serve_pages};

/// @AC-017 — BR-14: `tldr --platform osx ls` looks up the `osx` page, not the auto-detected
/// platform's (`linux`) page, and renders the osx page.
#[test]
fn test_ac_017__platform_flag_looks_up_requested_platform() {
    let mut server = mockito::Server::new();
    let _pages = serve_pages(
        &mut server,
        "ls",
        &[("osx", "osx listing"), ("linux", "linux listing")],
    );
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.args(["--platform", "osx", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("osx listing"))
        .stdout(predicate::str::contains("linux listing").not());
}

/// @AC-018 — BR-14: `TLDR_PLATFORM=windows tldr dir` resolves the platform to `windows` before
/// lookup, so the windows page is rendered rather than the auto-detected `linux` one.
#[test]
fn test_ac_018__env_platform_resolves_before_lookup() {
    let mut server = mockito::Server::new();
    let _pages = serve_pages(
        &mut server,
        "dir",
        &[("windows", "windows listing"), ("linux", "linux listing")],
    );
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("TLDR_PLATFORM", "windows")
        .arg("dir")
        .assert()
        .success()
        .stdout(predicate::str::contains("windows listing"))
        .stdout(predicate::str::contains("linux listing").not());
}

/// @AC-019 — BR-16: `TLDR_PLATFORM=invalid_xyz tldr ls` prints a yellow warning (SGR yellow,
/// colour forced with `-c`), then falls back to auto-detection and renders the page for the
/// detected platform with exit 0.
#[test]
fn test_ac_019__invalid_env_platform_warns_and_falls_back() {
    let detected = detect_platform();
    let mut server = mockito::Server::new();
    let _pages = serve_pages(&mut server, "ls", &[(detected, "detected listing")]);
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    let assert = cmd
        .env("TLDR_PLATFORM", "invalid_xyz")
        .arg("-c")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("detected listing"));

    let output = assert.get_output();
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        predicate::str::is_match(r"\x1b\[(?:[0-9];)*33m[^\x1b]*(?i:warning)")
            .expect("valid regex")
            .eval(&combined),
        "expected a yellow warning in output, got:\n{combined}"
    );
}
