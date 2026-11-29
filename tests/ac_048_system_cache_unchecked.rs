mod common;

use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

const SYSTEM_BODY: &str = "# ls\n\n> Served from the system cache.\n\n- Example:\n\n`ls -system`\n";

/// @AC-048 — BR-07: a system-cache `ls` page is served without a freshness check, so with
/// TLDR_CACHE_MAX_AGE=0 it is rendered and the network is never contacted.
#[test]
fn test_ac_048__system_cache_page_served_without_freshness_check() {
    let mut server = mockito::Server::new();
    let network = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .expect(0)
        .create();
    let cache = TempDir::new().expect("temp cache");
    let data = TempDir::new().expect("temp system cache");
    let system = data.path().join("tldr/pages/linux/ls.md");
    fs::create_dir_all(system.parent().expect("page has a parent")).expect("system dir");
    fs::write(&system, SYSTEM_BODY).expect("write system page");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .env("TLDR_CACHE_MAX_AGE", "0")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("Served from the system cache."));

    network.assert();
}
