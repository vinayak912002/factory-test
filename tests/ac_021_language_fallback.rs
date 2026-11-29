mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::isolate;

/// @AC-021 — BR-18, BR-19: with `TLDR_LANGUAGE=de`, when no German page exists on any platform
/// but the English page exists, `tldr ls` serves the English page and exits 0.
#[test]
fn ac_021__missing_language_page_falls_back_to_english() {
    let mut server = mockito::Server::new();
    let _german_linux = server
        .mock("GET", "/pages.de/linux/ls.md")
        .with_status(404)
        .create();
    let _german_common = server
        .mock("GET", "/pages.de/common/ls.md")
        .with_status(404)
        .create();
    let english = server
        .mock("GET", "/pages/linux/ls.md")
        .with_status(200)
        .with_body("# ls\n\n> English listing.\n\n- List files:\n\n`ls -1`\n")
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &format!("{}/pages", server.url()));
    cmd.env("TLDR_LANGUAGE", "de")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("English listing."));

    english.assert();
}
