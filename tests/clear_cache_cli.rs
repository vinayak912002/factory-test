#![allow(non_snake_case)]

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use mockito::Server;
use predicates::prelude::*;
use tempfile::TempDir;

const CACHED_LS: &str = "# ls\n\n> Cached copy.\n";
const NETWORK_LS: &str = "# ls\n\n> Network copy.\n\n- Fetched after clearing:\n\n`ls -l`\n";
// Every platform the lookup asks for a page besides `linux` (BR-17); each answers 404, a miss.
const OTHER_PLATFORMS: [&str; 8] = [
    "android", "common", "freebsd", "netbsd", "openbsd", "osx", "sunos", "windows",
];

fn tldr(cache: &Path, data_dirs: &str, pages: &str, download: &str) -> Command {
    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary is built");
    cmd.env("XDG_CACHE_HOME", cache)
        .env("XDG_DATA_DIRS", data_dirs)
        .env("TLDR_PAGES_SOURCE_LOCATION", pages)
        .env("TLDR_DOWNLOAD_CACHE_LOCATION", download)
        .env("TLDR_PLATFORM", "linux")
        .env("LANG", "C")
        .env_remove("TLDR_CACHE_ENABLED")
        .env_remove("TLDR_CACHE_MAX_AGE");
    cmd
}

// An empty `tldr` directory under the data dir is the system cache, so BR-07's
// /usr/share/tldr fallback is never reached on a host that has those pages installed.
fn data_dir_with_tldr() -> TempDir {
    let data = TempDir::new().expect("temp dir");
    fs::create_dir(data.path().join("tldr")).expect("make empty system cache dir");
    data
}

fn store(cache: &Path, language_dir: &str, platform: &str, command: &str, body: &str) -> PathBuf {
    let dir = cache.join("tldr").join(language_dir).join(platform);
    fs::create_dir_all(&dir).expect("make cached platform dir");
    let page = dir.join(format!("{command}.md"));
    fs::write(&page, body).expect("write cached page");
    page
}

// @AC-008 (BR-09): `tldr --clear-cache` removes the cached pages directory for every resolved
// language and exits 0. With `--language de`, the resolved languages are `de` and `en`.
#[test]
fn test_ac_008__clear_cache_removes_pages_directories_and_exits_zero() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let english = store(cache.path(), "pages", "linux", "ls", CACHED_LS);
    let german = store(cache.path(), "pages.de", "linux", "ls", CACHED_LS);
    let offline = Server::new();

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &offline.url(),
        &offline.url(),
    )
    .arg("--clear-cache")
    .arg("--language")
    .arg("de")
    .assert()
    .success()
    .code(0);

    assert!(
        !english.exists(),
        "BR-09: the `en` pages directory must be removed"
    );
    assert!(
        !german.exists(),
        "BR-09: the `de` pages directory must be removed"
    );
    assert!(
        !cache.path().join("tldr").join("pages").exists(),
        "AC-008: the pages directory must no longer exist"
    );
    assert!(
        !cache.path().join("tldr").join("pages.de").exists(),
        "AC-008: the pages.de directory must no longer exist"
    );
}

// @AC-009 (BR-05, BR-09): after `tldr --clear-cache`, `tldr ls` fetches the page from the network.
#[test]
fn test_ac_009__ls_after_clear_cache_fetches_from_network() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    store(cache.path(), "pages", "linux", "ls", CACHED_LS);
    let offline_download = Server::new();
    let mut pages = Server::new();
    let _other_platforms: Vec<_> = OTHER_PLATFORMS
        .iter()
        .map(|platform| {
            pages
                .mock("GET", format!("/{platform}/ls.md").as_str())
                .with_status(404)
                .create()
        })
        .collect();
    let network = pages
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(NETWORK_LS)
        .expect(1)
        .create();
    let data_dirs = data.path().display().to_string();

    tldr(
        cache.path(),
        &data_dirs,
        &offline_download.url(),
        &offline_download.url(),
    )
    .arg("--clear-cache")
    .assert()
    .success()
    .code(0);

    tldr(
        cache.path(),
        &data_dirs,
        &pages.url(),
        &offline_download.url(),
    )
    .arg("ls")
    .assert()
    .success()
    .code(0)
    .stdout(predicate::str::contains("Fetched after clearing"));

    network.assert();
}
