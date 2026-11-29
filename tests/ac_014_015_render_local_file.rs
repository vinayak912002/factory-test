mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::isolate;

const RENDER_PAGE: &str =
    "# testpage\n\n> A local page.\n\n- Show a file:\n\n`cat {{file}}`\n";

/// @AC-014 — BR-12: `--render <path>` renders the given local file to stdout and exits 0.
#[test]
fn test_ac_014__render_local_file_prints_page_and_exits_zero() {
    let dir = TempDir::new().expect("temp dir");
    std::fs::write(dir.path().join("testpage.md"), RENDER_PAGE).expect("write page");
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), "http://127.0.0.1:9");
    cmd.current_dir(dir.path())
        .args(["--render", "./testpage.md"])
        .assert()
        .success()
        .stdout(predicate::str::contains("A local page."));
}

/// @AC-015 — BR-12: `--render <missing>` exits 1 with a "no such file" error message.
#[test]
fn test_ac_015__render_missing_file_exits_one_with_message() {
    let dir = TempDir::new().expect("temp dir");
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), "http://127.0.0.1:9");
    cmd.current_dir(dir.path())
        .args(["--render", "./missing.md"])
        .assert()
        .code(1)
        .stderr(predicate::str::is_match("(?i)no such file").expect("valid regex"));
}
