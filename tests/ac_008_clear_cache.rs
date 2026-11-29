mod common;

use std::fs;

use assert_cmd::Command;
use tempfile::TempDir;

use common::{isolate, unreachable_url, LS_BODY};

/// @AC-008 — BR-09: `tldr --clear-cache` removes the cached `pages` directory for the resolved
/// language (`en`) from the user cache and exits 0.
#[test]
fn test_ac_008__clear_cache_removes_pages_dir_and_exits_zero() {
    let cache = TempDir::new().expect("temp cache");
    let data = TempDir::new().expect("temp system cache");
    let page = cache.path().join("tldr/pages/linux/ls.md");
    fs::create_dir_all(page.parent().expect("page has a parent")).expect("cache dir");
    fs::write(&page, LS_BODY).expect("write cached page");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &unreachable_url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .arg("--clear-cache")
        .assert()
        .success();

    assert!(
        !cache.path().join("tldr/pages").exists(),
        "--clear-cache must remove the cached pages directory"
    );
}
