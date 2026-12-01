use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use mockito::Server;
use tempfile::TempDir;

const PAGE: &str = "# name\n\n> Description.\n\n- Example:\n\n`name -a`\n";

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

// An empty `tldr` directory under the data dir is the system cache, so BR-07's
// /usr/share/tldr fallback is never reached on a host that has those pages installed.
fn data_dir_with_tldr() -> TempDir {
    let data = TempDir::new().expect("temp dir");
    fs::create_dir(data.path().join("tldr")).expect("make empty system cache dir");
    data
}

fn write_cached_page(cache: &Path, platform: &str, command: &str) -> PathBuf {
    let path = cache
        .join("tldr")
        .join("pages")
        .join(platform)
        .join(format!("{command}.md"));
    fs::create_dir_all(path.parent().expect("page has a parent dir")).expect("make page dir");
    fs::write(&path, PAGE).expect("write page");
    path
}

fn stdout_names(output: &[u8]) -> BTreeSet<String> {
    String::from_utf8(output.to_vec())
        .expect("stdout is UTF-8")
        .lines()
        .map(str::to_string)
        .collect()
}

fn stdout_lines(output: &[u8]) -> Vec<String> {
    String::from_utf8(output.to_vec())
        .expect("stdout is UTF-8")
        .lines()
        .map(str::to_string)
        .collect()
}

fn names(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

// @AC-010 (BR-10): `tldr --list` prints one command name per line for the current platform and exits 0.
#[test]
fn test_ac_010__list_prints_one_name_per_line_and_exits_zero() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "linux", "ls");
    write_cached_page(cache.path(), "linux", "git");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--list")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    assert_eq!(
        stdout_names(&output),
        names(&["git", "ls"]),
        "AC-010: --list prints each cached command name for the current platform on its own line"
    );
}

// @AC-011 (BR-10, BR-14): `tldr --list --platform linux` prints linux names, not the names of the
// platform that TLDR_PLATFORM would otherwise select (the flag takes precedence over the env var).
#[test]
fn test_ac_011__list_platform_flag_prints_that_platform_not_auto_detected() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "linux", "ls");
    write_cached_page(cache.path(), "osx", "launchctl");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .env("TLDR_PLATFORM", "osx")
    .arg("--list")
    .arg("--platform")
    .arg("linux")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    let listed = stdout_names(&output);
    assert_eq!(
        listed,
        names(&["ls"]),
        "AC-011: --list --platform linux prints only the linux command names"
    );
    assert!(
        !listed.contains("launchctl"),
        "AC-011: the osx-only name must not appear for --platform linux"
    );
}

// @AC-012 (BR-11): `tldr --search git` prints every cached command name containing `git`,
// matched case-insensitively, and exits 0.
#[test]
fn test_ac_012__search_prints_case_insensitive_substring_matches_and_exits_zero() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "linux", "git");
    write_cached_page(cache.path(), "linux", "git-commit");
    write_cached_page(cache.path(), "linux", "lazygit");
    write_cached_page(cache.path(), "linux", "GitTool");
    write_cached_page(cache.path(), "linux", "ls");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--search")
    .arg("git")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    let found = stdout_names(&output);
    for expected in ["git", "git-commit", "lazygit", "GitTool"] {
        assert!(
            found.contains(expected),
            "AC-012: --search git must print {expected}, got {found:?}"
        );
    }
    assert!(
        !found.contains("ls"),
        "AC-012: --search git must not print names without a git substring, got {found:?}"
    );
}

// @AC-012 (BR-11): the search output is exactly the set of matching command names, one per line,
// with no other names and no extra entries.
#[test]
fn test_ac_012__search_output_is_exactly_the_matching_names() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "linux", "git");
    write_cached_page(cache.path(), "linux", "git-commit");
    write_cached_page(cache.path(), "linux", "lazygit");
    write_cached_page(cache.path(), "linux", "ls");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--search")
    .arg("git")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    assert_eq!(
        stdout_names(&output),
        names(&["git", "git-commit", "lazygit"]),
        "AC-012: --search git prints exactly the cached names that contain git, one per line"
    );
}

// @AC-012 (BR-11): the keyword is matched case-insensitively, so an uppercase keyword finds
// lowercase command names as well as mixed-case ones.
#[test]
fn test_ac_012__search_keyword_case_does_not_matter() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "linux", "git");
    write_cached_page(cache.path(), "linux", "GitTool");
    write_cached_page(cache.path(), "linux", "ls");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--search")
    .arg("GIT")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    assert_eq!(
        stdout_names(&output),
        names(&["git", "GitTool"]),
        "AC-012: --search GIT matches git and GitTool case-insensitively and nothing else"
    );
}

// @AC-012 (BR-11): the match is against command names, not against the text of the pages.
#[test]
fn test_ac_012__search_does_not_match_page_body_text() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "linux", "ls");
    let body_only = cache
        .path()
        .join("tldr")
        .join("pages")
        .join("linux")
        .join("tar.md");
    fs::write(
        &body_only,
        "# tar\n\n> Works with git repositories.\n\n- Archive:\n\n`tar -c`\n",
    )
    .expect("write page");
    let server = Server::new();

    tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--search")
    .arg("git")
    .assert()
    .code(1);
}

// @AC-013 (BR-11): `tldr --search zzz_no_match_xyz` exits 1 and prints a no-match message.
#[test]
fn test_ac_013__search_without_matches_exits_one_with_message() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "linux", "ls");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--search")
    .arg("zzz_no_match_xyz")
    .assert()
    .code(1)
    .get_output()
    .clone();

    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !printed.trim().is_empty(),
        "AC-013: a search with no matches must print a no-match message"
    );
}

// @AC-010 (BR-10): `tldr --list` prints the names cached under `common` when the current platform
// has no pages, since BR-10's listing covers every platform in the platform list, `common` included.
#[test]
fn test_ac_010__list_prints_names_cached_only_under_common() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "common", "tar");
    write_cached_page(cache.path(), "common", "git");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--list")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    assert_eq!(
        stdout_names(&output),
        names(&["git", "tar"]),
        "AC-010 (BR-10): --list prints the common-platform names when the current platform has no pages"
    );
}

// @AC-012 (BR-11): `--search <part>` finds names cached only under `common` when the current
// platform has no pages, since the search covers every platform in the platform list.
#[test]
fn test_ac_012__search_finds_names_cached_only_under_common() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "common", "git");
    write_cached_page(cache.path(), "common", "git-commit");
    write_cached_page(cache.path(), "common", "tar");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--search")
    .arg("git")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    assert_eq!(
        stdout_names(&output),
        names(&["git", "git-commit"]),
        "AC-012 (BR-11): --search git prints the matching names cached under common"
    );
}

// @AC-012 (BR-11): an empty keyword is a substring of every name, so `--search ""` prints every
// cached name, including those cached only under `common`, and exits 0.
#[test]
fn test_ac_012__search_empty_keyword_prints_names_cached_only_under_common() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "common", "git");
    write_cached_page(cache.path(), "common", "tar");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--search")
    .arg("")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    assert_eq!(
        stdout_names(&output),
        names(&["git", "tar"]),
        "AC-012 (BR-11): --search \"\" prints every cached name, including the common ones"
    );
}

// @AC-010 (BR-10): a command cached under both the current platform and `common` is listed once,
// since `--list` with no `--platform` covers every platform in the platform list with names deduplicated.
#[test]
fn test_ac_010__list_prints_name_cached_under_two_platforms_exactly_once() {
    let cache = TempDir::new().expect("temp dir");
    let data = data_dir_with_tldr();
    write_cached_page(cache.path(), "linux", "ls");
    write_cached_page(cache.path(), "common", "ls");
    let server = Server::new();

    let output = tldr(
        cache.path(),
        &data.path().display().to_string(),
        &server.url(),
    )
    .arg("--list")
    .assert()
    .success()
    .code(0)
    .get_output()
    .stdout
    .clone();

    let lines = stdout_lines(&output);
    assert_eq!(
        lines.iter().filter(|line| line.as_str() == "ls").count(),
        1,
        "AC-010 (BR-10): ls cached under linux and common must be printed exactly once, got {lines:?}"
    );
}
