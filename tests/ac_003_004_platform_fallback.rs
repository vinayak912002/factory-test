mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, serve_pages};

/// @AC-003 — BR-02, BR-14: when a page exists for both the detected platform (`linux`) and
/// `common`, the platform-specific page is rendered to stdout and the process exits 0.
#[test]
fn test_ac_003__platform_specific_page_preferred_over_common() {
    let mut server = mockito::Server::new();
    let _pages = serve_pages(
        &mut server,
        "ls",
        &[("linux", "linux listing"), ("common", "common listing")],
    );
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("linux listing"))
        .stdout(predicate::str::contains("common listing").not());
}

/// @AC-004 — BR-03: when a page exists only for `common`, it is rendered and exits 0, with no
/// error and no platform warning on stderr.
#[test]
fn test_ac_004__common_page_shown_without_error_or_platform_warning() {
    let mut server = mockito::Server::new();
    let _pages = serve_pages(&mut server, "ls", &[("common", "common listing")]);
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("common listing"))
        .stderr(
            predicate::str::is_match("(?i)warning|error")
                .expect("valid regex")
                .not(),
        );
}
