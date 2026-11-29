mod common;

use std::fs;
use std::path::Path;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, unreachable_url, LS_BODY};

fn write_cached_page(cache: &Path, platform: &str, command: &str) {
    let page = cache.join(format!("tldr/pages/{platform}/{command}.md"));
    fs::create_dir_all(page.parent().expect("page has a parent")).expect("cache dir");
    fs::write(&page, LS_BODY).expect("write cached page");
}

fn search_cache() -> TempDir {
    let cache = TempDir::new().expect("temp cache");
    write_cached_page(cache.path(), "linux", "git-commit");
    write_cached_page(cache.path(), "linux", "git-log");
    write_cached_page(cache.path(), "linux", "ls");
    cache
}

/// @AC-012 — BR-11: `tldr --search git` prints every cached command name containing `git` and
/// exits 0, and leaves out names that do not contain it.
#[test]
fn test_ac_012__search_prints_matching_names_and_exits_zero() {
    let cache = search_cache();
    let data = TempDir::new().expect("temp system cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &unreachable_url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .args(["--search", "git"])
        .assert()
        .success()
        .stdout(predicate::str::contains("git-commit"))
        .stdout(predicate::str::contains("git-log"))
        .stdout(predicate::str::contains("ls").not());
}

/// @AC-012 — BR-11: the match is case-insensitive, so `--search GIT` also finds `git-commit`.
#[test]
fn test_ac_012__search_is_case_insensitive() {
    let cache = search_cache();
    let data = TempDir::new().expect("temp system cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &unreachable_url());
    cmd.env("XDG_DATA_DIRS", data.path())
        .args(["--search", "GIT"])
        .assert()
        .success()
        .stdout(predicate::str::contains("git-commit"))
        .stdout(predicate::str::contains("git-log"));
}

/// @AC-013 — BR-11: `tldr --search zzz_no_match_xyz` exits 1 and prints a no-match message.
#[test]
fn test_ac_013__search_no_match_exits_one_with_message() {
    let cache = search_cache();
    let data = TempDir::new().expect("temp system cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &unreachable_url());
    let output = cmd
        .env("XDG_DATA_DIRS", data.path())
        .args(["--search", "zzz_no_match_xyz"])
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
        "--search with no match must print a no-match message"
    );
    assert!(
        !printed.contains("git-"),
        "--search with no match must not print unrelated command names, got {printed:?}"
    );
}
