mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

/// @AC-047 — BR-20: `-c ls` produces ANSI escape codes even though stdout is not a TTY.
#[test]
fn test_ac_047__force_color_emits_ansi_when_stdout_not_tty() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.arg("-c")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"\x1b\[[0-9;]*m").expect("valid regex"))
        .stdout(predicate::str::contains("List directory contents."));

    page.assert();
}
