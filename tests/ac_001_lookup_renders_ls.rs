mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

/// @AC-001 — BR-02, BR-05, BR-06: `tldr ls` renders the linux page with coloured output to
/// stdout and exits 0. Colour is requested with `-c`, since stdout is not a TTY here (AC-047).
#[test]
fn test_ac_001__ls_renders_linux_page_with_colour_and_exits_zero() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");
    let data = TempDir::new().expect("temp system cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .args(["-c", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"\x1b\[[0-9;]*m").expect("valid regex"))
        .stdout(predicate::str::contains("List directory contents."));

    page.assert();
}
