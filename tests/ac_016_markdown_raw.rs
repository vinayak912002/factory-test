mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

/// @AC-016 — BR-13: `--markdown ls` prints the raw Markdown source to stdout with no ANSI escape codes.
#[test]
fn test_ac_016__markdown_prints_raw_source_without_ansi() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.args(["--markdown", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains(LS_BODY))
        .stdout(predicate::str::contains("\x1b").not());

    page.assert();
}
