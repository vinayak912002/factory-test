#![allow(non_snake_case)]

use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use mockito::{Matcher, Mock, Server, ServerGuard};
use predicates::prelude::*;
use tempfile::TempDir;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

const LS_PAGE: &str = "# ls\n\n> List directory contents.\n\n- List all files:\n\n`ls -a`\n";
const TAR_PAGE: &str = "# tar\n\n> Archiving utility.\n\n- Extract a file:\n\n`tar -xf file.tar`\n";
const ESCAPED_PAGE: &str = "# escaped\n\n> ESCAPED.\n\n- Must never be written:\n\n`rm -rf ~`\n";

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

fn bundle(entries: &[(&str, &str)]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body) in entries {
        writer
            .start_file(*name, SimpleFileOptions::default())
            .expect("start zip entry");
        writer.write_all(body.as_bytes()).expect("write zip entry");
    }
    writer.finish().expect("finish zip").into_inner()
}

fn bundle_mock(server: &mut Server, path: &str, zip_bytes: Vec<u8>) -> Mock {
    server
        .mock("GET", path)
        .with_status(200)
        .with_body(zip_bytes)
        .expect(1)
        .create()
}

fn offline_server() -> ServerGuard {
    Server::new()
}

// Any request to this server fails the test: the network must not be used. The returned mock
// must be asserted at the end of the test.
fn no_request_mock(server: &mut ServerGuard) -> Mock {
    server
        .mock("GET", Matcher::Any)
        .with_status(500)
        .expect(0)
        .create()
}

fn cached_page(cache: &Path, language_dir: &str, platform: &str, command: &str) -> PathBuf {
    cache
        .join("tldr")
        .join(language_dir)
        .join(platform)
        .join(format!("{command}.md"))
}

fn files_containing(dir: &Path, needle: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).expect("read dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            found.extend(files_containing(&path, needle));
        } else if fs::read(&path)
            .map(|bytes| String::from_utf8_lossy(&bytes).contains(needle))
            .unwrap_or(false)
        {
            found.push(path);
        }
    }
    found
}

// @AC-006 (BR-08): `tldr --update` downloads the bundle into the cache and exits 0.
#[test]
fn test_ac_006__update_fills_cache_and_exits_zero() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let mut server = Server::new();
    let zip_bytes = bundle(&[("linux/ls.md", LS_PAGE), ("common/tar.md", TAR_PAGE)]);
    let download = bundle_mock(&mut server, "/tldr-pages.en.zip", zip_bytes);
    let download_url = format!("{}/tldr.zip", server.url());
    let mut offline = offline_server();
    let no_request = no_request_mock(&mut offline);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &offline.url(),
        &download_url,
    )
    .arg("--update")
    .assert()
    .success()
    .code(0);

    download.assert();
    no_request.assert();
    assert_eq!(
        fs::read_to_string(cached_page(cache.path(), "pages", "linux", "ls")).expect("ls cached"),
        LS_PAGE
    );
    assert_eq!(
        fs::read_to_string(cached_page(cache.path(), "pages", "common", "tar"))
            .expect("tar cached"),
        TAR_PAGE
    );
}

// @AC-007 (BR-05, BR-06, BR-08): after `tldr --update`, `tldr ls` is served from the cache
// with the network unreachable.
#[test]
fn test_ac_007__ls_after_update_is_served_from_cache_offline() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let mut server = Server::new();
    let zip_bytes = bundle(&[("linux/ls.md", LS_PAGE)]);
    let download = bundle_mock(&mut server, "/tldr-pages.en.zip", zip_bytes);
    let download_url = format!("{}/tldr.zip", server.url());
    let data_dirs = data.path().display().to_string();
    let mut first_offline = offline_server();
    let first_no_request = no_request_mock(&mut first_offline);

    tldr(
        cache.path(),
        &data_dirs,
        &first_offline.url(),
        &download_url,
    )
    .arg("--update")
    .assert()
    .success()
    .code(0);
    download.assert();
    first_no_request.assert();

    let mut offline = offline_server();
    let no_request = no_request_mock(&mut offline);
    tldr(cache.path(), &data_dirs, &offline.url(), &offline.url())
        .arg("ls")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("List all files"));
    no_request.assert();
}

// @AC-049 (BR-08, BR-02): `tldr --update ls` updates the cache, then renders the `ls` page and exits 0.
#[test]
fn test_ac_049__update_with_command_renders_page_after_updating() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let mut server = Server::new();
    let zip_bytes = bundle(&[("linux/ls.md", LS_PAGE)]);
    let download = bundle_mock(&mut server, "/tldr-pages.en.zip", zip_bytes);
    let download_url = format!("{}/tldr.zip", server.url());
    let mut offline = offline_server();
    let no_request = no_request_mock(&mut offline);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &offline.url(),
        &download_url,
    )
    .arg("--update")
    .arg("ls")
    .assert()
    .success()
    .code(0)
    .stdout(predicate::str::contains("List all files"));

    download.assert();
    no_request.assert();
    assert!(cached_page(cache.path(), "pages", "linux", "ls").is_file());
}

// @AC-053 (BR-34, BR-08): with one language's bundle missing (404), `tldr --update` warns naming
// that language, stores the other language's pages, and exits 0.
#[test]
fn test_ac_053__missing_language_bundle_warns_and_keeps_other_language() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let mut server = Server::new();
    let missing = server
        .mock("GET", "/tldr-pages.de.zip")
        .with_status(404)
        .expect(1)
        .create();
    let zip_bytes = bundle(&[("linux/ls.md", LS_PAGE)]);
    let download = bundle_mock(&mut server, "/tldr-pages.en.zip", zip_bytes);
    let download_url = format!("{}/tldr.zip", server.url());
    let mut offline = offline_server();
    let no_request = no_request_mock(&mut offline);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &offline.url(),
        &download_url,
    )
    .arg("--update")
    .arg("--language")
    .arg("de")
    .assert()
    .success()
    .code(0)
    .stderr(predicate::str::is_match(r"(?i)warning").expect("valid regex"))
    .stderr(predicate::str::is_match(r"\bde\b").expect("valid regex"));

    missing.assert();
    download.assert();
    no_request.assert();
    assert!(cached_page(cache.path(), "pages", "linux", "ls").is_file());
}

// @AC-054 (BR-35, BR-08): `tldr --update` with unsafe bundle entries (absolute, `..`, `\`) writes
// none of them anywhere, stores the other pages, and exits 0.
#[test]
fn test_ac_054__unsafe_bundle_entries_are_not_written_and_other_pages_stored() {
    let sandbox = TempDir::new().expect("temp dir");
    let cache = sandbox.path().join("cache");
    fs::create_dir(&cache).expect("make cache dir");
    let data = data_dir_with_tldr();
    let absolute_target = format!("{}/outside/linux/absolute.md", sandbox.path().display());
    let zip_bytes = bundle(&[
        ("linux/ls.md", LS_PAGE),
        (absolute_target.as_str(), ESCAPED_PAGE),
        ("linux/../../escaped.md", ESCAPED_PAGE),
        ("..\\linux/backslash.md", ESCAPED_PAGE),
    ]);
    let mut server = Server::new();
    let download = bundle_mock(&mut server, "/tldr-pages.en.zip", zip_bytes);
    let download_url = format!("{}/tldr.zip", server.url());
    let mut offline = offline_server();
    let no_request = no_request_mock(&mut offline);

    tldr(
        &cache,
        &data.path().display().to_string(),
        &offline.url(),
        &download_url,
    )
    .arg("--update")
    .assert()
    .success()
    .code(0);

    download.assert();
    no_request.assert();
    assert_eq!(
        fs::read_to_string(cached_page(&cache, "pages", "linux", "ls")).expect("ls cached"),
        LS_PAGE
    );
    let written = files_containing(sandbox.path(), "ESCAPED");
    assert!(
        written.is_empty(),
        "BR-35: an unsafe entry must not be written, found {written:?}"
    );
}
