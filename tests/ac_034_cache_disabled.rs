mod common;

use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

const CACHED_BODY: &str =
    "# ls\n\n> Cached user-cache description.\n\n- Example:\n\n`ls -cached`\n";
const SYSTEM_BODY: &str = "# ls\n\n> System-cache description.\n\n- Example:\n\n`ls -system`\n";

/// @AC-034 — BR-06: with TLDR_CACHE_ENABLED=0, `tldr ls` reads neither the system cache nor the
/// user cache, fetches the page over the network, and leaves the user-cache file unchanged.
#[test]
fn test_ac_034__cache_disabled_goes_to_network_and_leaves_cache_untouched() {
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
    let system = data.path().join("tldr/pages/linux/ls.md");
    fs::create_dir_all(system.parent().expect("page has a parent")).expect("system dir");
    fs::write(&system, SYSTEM_BODY).expect("write system page");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .env("TLDR_CACHE_ENABLED", "0")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."))
        .stdout(predicate::str::contains("System-cache description.").not())
        .stdout(predicate::str::contains("Cached user-cache description.").not());

    page.assert();
    assert_eq!(
        fs::read(&cached).expect("read user-cache page"),
        CACHED_BODY.as_bytes(),
        "the user-cache page must not be rewritten when the cache is disabled"
    );
}
