mod common;

use std::fs;
use std::path::Path;

use assert_cmd::Command;
use tempfile::TempDir;

use common::{isolate, unreachable_url, LS_BODY};

fn write_cached_page(cache: &Path, platform: &str, command: &str) {
    let page = cache.join(format!("tldr/pages/{platform}/{command}.md"));
    fs::create_dir_all(page.parent().expect("page has a parent")).expect("cache dir");
    fs::write(&page, LS_BODY).expect("write cached page");
}

fn stdout_lines(stdout: &[u8]) -> Vec<String> {
    let mut lines: Vec<String> = String::from_utf8_lossy(stdout)
        .lines()
        .map(str::to_string)
        .collect();
    lines.sort();
    lines
}

/// @AC-010 — BR-10: `tldr --list` prints every cached command name for the current platform and
/// language, one per line, and exits 0.
#[test]
fn test_ac_010__list_prints_one_name_per_line_and_exits_zero() {
    let cache = TempDir::new().expect("temp cache");
    let data = TempDir::new().expect("temp system cache");
    write_cached_page(cache.path(), "linux", "ls");
    write_cached_page(cache.path(), "linux", "cat");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &unreachable_url());
    let output = cmd
        .env("XDG_DATA_DIRS", data.path())
        .arg("--list")
        .assert()
        .success()
        .get_output()
        .clone();

    assert_eq!(
        stdout_lines(&output.stdout),
        vec!["cat".to_string(), "ls".to_string()],
        "--list must print each cached command name on its own line"
    );
}

/// @AC-011 — BR-10, BR-14: `tldr --list --platform linux` prints the linux command names, not the
/// names of the platform that would be auto-detected (here forced by `TLDR_PLATFORM=osx`).
#[test]
fn test_ac_011__list_platform_flag_prints_that_platforms_names() {
    let cache = TempDir::new().expect("temp cache");
    let data = TempDir::new().expect("temp system cache");
    write_cached_page(cache.path(), "linux", "ls");
    write_cached_page(cache.path(), "osx", "launchctl");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &unreachable_url());
    let output = cmd
        .env("XDG_DATA_DIRS", data.path())
        .env("TLDR_PLATFORM", "osx")
        .args(["--list", "--platform", "linux"])
        .assert()
        .success()
        .get_output()
        .clone();

    let lines = stdout_lines(&output.stdout);
    assert!(
        lines.iter().any(|line| line == "ls"),
        "--list --platform linux must print the linux command ls, got {lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line == "launchctl"),
        "--list --platform linux must not print osx-only command names, got {lines:?}"
    );
}
