mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

/// @AC-039 — BR-28: with `TLDR_ALLOW_INSECURE=1` the page is fetched and rendered, and a yellow
/// warning is printed on stderr (SGR yellow, colour forced with `-c`).
#[test]
fn test_ac_039__insecure_mode_connects_and_prints_warning() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("TLDR_ALLOW_INSECURE", "1")
        .arg("-c")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."))
        .stderr(
            predicate::str::is_match(r"\x1b\[(?:[0-9];)*33m[^\x1b]*(?i:warning)")
                .expect("valid regex"),
        );

    page.assert();
}
