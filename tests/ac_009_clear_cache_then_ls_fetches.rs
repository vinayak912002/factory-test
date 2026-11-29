mod common;

use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

const CACHED_BODY: &str = "# ls\n\n> Stale cached description.\n\n- Example:\n\n`ls -cached`\n";

/// @AC-009 — BR-05, BR-09: after `tldr --clear-cache`, `tldr ls` finds no cached page and
/// fetches it from the network, rendering the network copy.
#[test]
fn test_ac_009__ls_after_clear_cache_fetches_from_network() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");
    let data = TempDir::new().expect("temp system cache");
    let cached = cache.path().join("tldr/pages/linux/ls.md");
    fs::create_dir_all(cached.parent().expect("page has a parent")).expect("cache dir");
    fs::write(&cached, CACHED_BODY).expect("write cached page");

    let mut clear = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut clear, cache.path(), &server.url());
    clear
        .env("XDG_DATA_DIRS", data.path())
        .arg("--clear-cache")
        .assert()
        .success();

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."))
        .stdout(predicate::str::contains("Stale cached description.").not());

    page.assert();
}
