mod common;

use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

const CACHED_BODY: &str = "# ls\n\n> Stale cached description.\n\n- Example:\n\n`ls -cached`\n";

/// @AC-033 — BR-06: with TLDR_CACHE_MAX_AGE=0, `tldr ls` treats the freshly written user-cache
/// page as stale, fetches the page over the network, and renders the network copy.
#[test]
fn test_ac_033__zero_max_age_fetches_over_network_despite_fresh_cache() {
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

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .env("TLDR_CACHE_MAX_AGE", "0")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."))
        .stdout(predicate::str::contains("Stale cached description.").not());

    page.assert();
}
