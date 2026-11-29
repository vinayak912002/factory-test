mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, serve_pages};

/// @AC-045 — BR-15: `ls` found only on `osx`, with `TLDR_PLATFORM=linux` and no `--platform`,
/// renders the osx page and prints a warning, on stdout or stderr, that names `osx`. The served
/// description avoids the word `osx`, so only the warning can supply it.
#[test]
fn test_ac_045__non_current_platform_page_triggers_named_warning() {
    let mut server = mockito::Server::new();
    let _pages = serve_pages(&mut server, "ls", &[("osx", "remote listing")]);
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    let assert = cmd
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("remote listing"));

    let output = assert.get_output();
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        predicate::str::is_match("(?i)warning")
            .expect("valid regex")
            .eval(&combined),
        "expected a warning, got:\n{combined}"
    );
    assert!(
        combined.contains("osx"),
        "expected the warning to name 'osx', got:\n{combined}"
    );
}

/// @AC-046 — BR-17: when `linux` and `osx` both have an `ls` page, `tldr ls` renders the linux
/// page and prints a note naming the other platform (`osx`) in its output.
#[test]
fn test_ac_046__multiple_platform_pages_print_note_listing_others() {
    let mut server = mockito::Server::new();
    let _pages = serve_pages(
        &mut server,
        "ls",
        &[("linux", "linux listing"), ("osx", "osx listing")],
    );
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    let assert = cmd
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("linux listing"));

    let output = assert.get_output();
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        combined.contains("osx"),
        "expected a note naming the other platform 'osx', got:\n{combined}"
    );
}
