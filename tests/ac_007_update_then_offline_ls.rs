mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{bundle_zip, isolate, unreachable_url, LS_BODY};

/// @AC-007 — BR-05, BR-06, BR-08: after `tldr --update`, `tldr ls` is served from the user cache
/// without a network request, so it still renders the page with the page source unreachable.
#[test]
fn test_ac_007__ls_after_update_served_from_cache_with_network_unreachable() {
    let mut server = mockito::Server::new();
    let bundle = server
        .mock("GET", "/tldr-pages.en.zip")
        .with_status(200)
        .with_body(bundle_zip(&[("linux/ls.md", LS_BODY)]))
        .create();
    let cache = TempDir::new().expect("temp cache");
    let data = TempDir::new().expect("temp system cache");
    let download = format!("{}/tldr.zip", server.url());

    let mut update = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut update, cache.path(), &server.url());
    update
        .env("XDG_DATA_DIRS", data.path())
        .env("TLDR_DOWNLOAD_CACHE_LOCATION", &download)
        .arg("--update")
        .assert()
        .success();
    bundle.assert();

    let mut ls = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut ls, cache.path(), &unreachable_url());
    ls.env("XDG_DATA_DIRS", data.path())
        .env("TLDR_DOWNLOAD_CACHE_LOCATION", &download)
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."));
}
