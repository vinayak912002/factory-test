mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{bundle_zip, isolate, LS_BODY};

/// @AC-049 — BR-08, BR-02: `tldr --update ls` downloads the bundle, does not exit after updating
/// because a command is present, and renders the `ls` page from the freshly updated cache.
#[test]
fn test_ac_049__update_then_ls_updates_cache_and_renders_page() {
    let mut server = mockito::Server::new();
    let bundle = server
        .mock("GET", "/tldr-pages.en.zip")
        .with_status(200)
        .with_body(bundle_zip(&[("linux/ls.md", LS_BODY)]))
        .create();
    let cache = TempDir::new().expect("temp cache");
    let data = TempDir::new().expect("temp system cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .env(
            "TLDR_DOWNLOAD_CACHE_LOCATION",
            format!("{}/tldr.zip", server.url()),
        )
        .args(["--update", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."));

    bundle.assert();
}
