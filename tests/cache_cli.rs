use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use mockito::{Matcher, Mock, Server};
use predicates::prelude::*;
use tempfile::TempDir;

const LS_PAGE: &str = "# ls\n\n> List directory contents.\n\n- List all files:\n\n`ls -a`\n";
const NETWORK_PAGE: &str = "# ls\n\n> NETWORK.\n\n- Network page:\n\n`ls -n`\n";
const CACHED_PAGE: &str = "# ls\n\n> CACHED.\n\n- Cached page:\n\n`ls -c`\n";
const SYSTEM_PAGE: &str = "# ls\n\n> SYSTEM.\n\n- System page:\n\n`ls -s`\n";

fn tldr(cache: &Path, data_dirs: &str, source: &str) -> Command {
    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary is built");
    cmd.env("XDG_CACHE_HOME", cache)
        .env("XDG_DATA_DIRS", data_dirs)
        .env("TLDR_PAGES_SOURCE_LOCATION", source)
        .env("TLDR_PLATFORM", "linux")
        .env("LANG", "C")
        .env_remove("TLDR_CACHE_ENABLED")
        .env_remove("TLDR_CACHE_MAX_AGE");
    cmd
}

fn ls_mock(server: &mut Server, body: &str, hits: usize) -> Mock {
    server
        .mock("GET", Matcher::Regex(r"^/[^/]+/ls\.md$".to_string()))
        .with_status(200)
        .with_body(body)
        .expect_at_least(hits)
        .create()
}

fn linux_ls_mock_never_hit(server: &mut Server, body: &str) -> Mock {
    server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(body)
        .expect(0)
        .create()
}

// The lookup also asks the other platforms for the page (BR-17); those misses answer 404.
fn other_platforms_ls_mock_missing(server: &mut Server) -> Mock {
    server
        .mock(
            "GET",
            Matcher::Regex(
                r"^/(android|common|freebsd|netbsd|openbsd|osx|sunos|windows)/ls\.md$".to_string(),
            ),
        )
        .with_status(404)
        .create()
}

// An empty `tldr` directory under the data dir is the system cache, so BR-07's
// /usr/share/tldr fallback is never reached on a host that has those pages installed.
fn data_dir_with_tldr() -> TempDir {
    let data = TempDir::new().expect("temp dir");
    fs::create_dir(data.path().join("tldr")).expect("make empty system cache dir");
    data
}

fn write_page(tldr_root: &Path, bytes: &[u8]) -> PathBuf {
    let path = tldr_root.join("pages").join("linux").join("ls.md");
    fs::create_dir_all(path.parent().expect("page has a parent dir")).expect("make page dir");
    fs::write(&path, bytes).expect("write page");
    path
}

// @AC-001 (BR-02, BR-05, BR-06): `tldr ls` renders the page with coloured output to stdout and exits 0.
// The test has no terminal, so `-c` stands in for one (colour is otherwise only on a TTY).
#[test]
fn test_ac_001__ls_renders_coloured_page_and_exits_zero() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let mut server = Server::new();
    let page = ls_mock(&mut server, LS_PAGE, 1);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("-c")
    .arg("ls")
    .assert()
    .success()
    .code(0)
    .stdout(predicate::str::contains("List all files"))
    .stdout(predicate::str::contains("\u{1b}["));

    page.assert();
}

// @AC-033 (BR-06): with TLDR_CACHE_MAX_AGE=0 a cached page is fetched again over the network.
#[test]
fn test_ac_033__max_age_zero_fetches_cached_page_over_network() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_page(&cache.path().join("tldr"), CACHED_PAGE.as_bytes());
    let data_dirs = data.path().display().to_string();
    let mut server = Server::new();
    let page = ls_mock(&mut server, NETWORK_PAGE, 1);

    tldr(cache.path(), &data_dirs, &server.url())
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("CACHED"));

    tldr(cache.path(), &data_dirs, &server.url())
        .env("TLDR_CACHE_MAX_AGE", "0")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("NETWORK"))
        .stdout(predicate::str::contains("CACHED").not());

    page.assert();
}

// @AC-034 (BR-06): with TLDR_CACHE_ENABLED=0 the cache is neither read nor written.
#[test]
fn test_ac_034__cache_disabled_fetches_and_leaves_cache_file_alone() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let path = write_page(&cache.path().join("tldr"), CACHED_PAGE.as_bytes());
    let mut server = Server::new();
    let page = ls_mock(&mut server, NETWORK_PAGE, 1);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .env("TLDR_CACHE_ENABLED", "0")
    .arg("ls")
    .assert()
    .success()
    .stdout(predicate::str::contains("NETWORK"))
    .stdout(predicate::str::contains("CACHED").not());

    page.assert();
    assert_eq!(
        fs::read(&path).expect("cache file still exists"),
        CACHED_PAGE.as_bytes(),
        "AC-034: a disabled cache must not overwrite the stored page"
    );
}

// @AC-048 (BR-07): a system-cache page is served without a freshness check even with TLDR_CACHE_MAX_AGE=0.
#[test]
fn test_ac_048__system_cache_page_served_without_freshness_check() {
    let cache = TempDir::new().expect("temp dir");
    let data = TempDir::new().expect("temp dir");
    write_page(&data.path().join("tldr"), SYSTEM_PAGE.as_bytes());
    let mut server = Server::new();
    let page = linux_ls_mock_never_hit(&mut server, NETWORK_PAGE);
    let _missing = other_platforms_ls_mock_missing(&mut server);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .env("TLDR_CACHE_MAX_AGE", "0")
    .arg("ls")
    .assert()
    .success()
    .stdout(predicate::str::contains("SYSTEM"))
    .stdout(predicate::str::contains("NETWORK").not());

    page.assert();
}

// @AC-051 (BR-32, BR-05): an empty cached page file is fetched again and the new page is rendered and stored.
#[test]
fn test_ac_051__empty_cached_page_is_fetched_again_and_stored() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let path = write_page(&cache.path().join("tldr"), b"");
    let mut server = Server::new();
    let page = ls_mock(&mut server, LS_PAGE, 1);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("ls")
    .assert()
    .success()
    .stdout(predicate::str::contains("List all files"));

    page.assert();
    assert_eq!(
        fs::read(&path).expect("page stored"),
        LS_PAGE.as_bytes(),
        "BR-05: the fetched page replaces the empty cache entry"
    );
}

// @AC-051 (BR-32, BR-05): a cached page file that is not valid UTF-8 is fetched again and the new page is rendered and stored.
#[test]
fn test_ac_051__non_utf8_cached_page_is_fetched_again_and_stored() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    let path = write_page(&cache.path().join("tldr"), &[0xff, 0xfe, b'#', 0x80]);
    let mut server = Server::new();
    let page = ls_mock(&mut server, LS_PAGE, 1);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("ls")
    .assert()
    .success()
    .stdout(predicate::str::contains("List all files"));

    page.assert();
    assert_eq!(
        fs::read(&path).expect("page stored"),
        LS_PAGE.as_bytes(),
        "BR-05: the fetched page replaces the non-UTF-8 cache entry"
    );
}

// @AC-055 (BR-36, BR-05): with a user cache directory that cannot be written to, `tldr ls` renders the page and exits 0.
// The cache root is a regular file, so no page directory can be created under it, whoever runs the test.
#[test]
fn test_ac_055__read_only_user_cache_renders_page_and_exits_zero() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    fs::write(cache.path().join("tldr"), b"not a directory")
        .expect("make cache root a regular file");
    let mut server = Server::new();
    let page = ls_mock(&mut server, LS_PAGE, 1);

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("ls")
    .assert()
    .success()
    .code(0)
    .stdout(predicate::str::contains("List all files"))
    .stderr(predicate::str::contains("cache").not());

    page.assert();
}

// @AC-056 (BR-07): with XDG_DATA_DIRS holding an empty entry, the current directory's `tldr` is not the system cache.
#[test]
fn test_ac_056__empty_data_dir_entry_ignores_current_directory_tldr() {
    let work = TempDir::new().expect("temp dir");
    let cache = TempDir::new().expect("temp dir");
    let share = TempDir::new().expect("temp dir");
    let cwd = work.path().join("cwd");
    fs::create_dir(&cwd).expect("make cwd");
    write_page(&cwd.join("tldr"), b"# ls\n\n> FROM CWD.\n");
    write_page(&share.path().join("tldr"), b"# ls\n\n> FROM SHARE.\n");
    let data_dirs = format!(":{}", share.path().display());
    let mut server = Server::new();
    let page = linux_ls_mock_never_hit(&mut server, NETWORK_PAGE);
    let _missing = other_platforms_ls_mock_missing(&mut server);

    tldr(cache.path(), &data_dirs, &server.url())
        .current_dir(&cwd)
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("FROM SHARE"))
        .stdout(predicate::str::contains("FROM CWD").not());

    page.assert();
}
