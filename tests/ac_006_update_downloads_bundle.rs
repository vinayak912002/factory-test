mod common;

use std::fs;

use assert_cmd::Command;
use tempfile::TempDir;

use common::{bundle_zip, isolate, LS_BODY};

/// @AC-006 — BR-08, BR-27: `tldr --update` downloads the `en` zip bundle from
/// `TLDR_DOWNLOAD_CACHE_LOCATION` (`tldr-pages.en.zip` beside `tldr.zip`), stores its linux
/// `ls` page in the user cache, and exits 0 with no other command-producing arguments.
#[test]
fn test_ac_006__update_downloads_bundle_fills_cache_and_exits_zero() {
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
        .arg("--update")
        .assert()
        .success();

    bundle.assert();
    let stored = fs::read(cache.path().join("tldr/pages/linux/ls.md"))
        .expect("update must store the linux ls page in the user cache");
    assert_eq!(stored, LS_BODY.as_bytes());
}
