mod common;

use std::io::Write;
use std::time::Duration;

use assert_cmd::Command;
use mockito::Matcher;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, isolation_env, not_found_everywhere, GIT_COMMIT_BODY, LS_BODY};

/// @AC-002 — BR-01, BR-02: `tldr git commit` looks up `git-commit`, prints the page, exits 0.
#[test]
fn test_ac_002__git_commit_lookup_prints_page_and_exits_zero() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/git-commit.md")
        .with_status(200)
        .with_body(GIT_COMMIT_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.args(["git", "commit"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Record changes to the repository.",
        ));

    page.assert();
}

/// @AC-005 — BR-04: a page missing on every platform exits 1 with a "not available" message naming the command.
#[test]
fn test_ac_005__unknown_page_exits_one_with_not_available_message() {
    let mut server = mockito::Server::new();
    let _missing = not_found_everywhere(&mut server, "nosuchpage");
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.arg("nosuchpage")
        .assert()
        .code(1)
        .stderr(predicate::str::contains("not available"))
        .stderr(predicate::str::contains("nosuchpage"))
        .stderr(predicate::str::contains("http"));
}

/// @AC-035 — BR-26: TLDR_PAGES_SOURCE_LOCATION sets the base of the fetch URL, trailing slashes stripped.
#[test]
fn test_ac_035__custom_source_env_builds_fetch_url() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/pages/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &format!("{}/pages/", server.url()));
    cmd.arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."));

    page.assert();
}

/// @AC-036 — BR-26: `--source <url>` overrides TLDR_PAGES_SOURCE_LOCATION for that invocation.
#[test]
fn test_ac_036__source_flag_overrides_source_env() {
    let mut pages = mockito::Server::new();
    let page = pages
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let unused = mockito::Server::new();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &unused.url());
    cmd.args(["--source", &pages.url(), "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("List directory contents."));

    page.assert();
}

/// @AC-037 — BR-25: HTTP requests carry a User-Agent beginning with `tldr-rust-client/`.
#[test]
fn test_ac_037__requests_send_tldr_rust_client_user_agent() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .match_header(
            "user-agent",
            Matcher::Regex("^tldr-rust-client/".to_string()),
        )
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.arg("ls").assert().success();

    page.assert();
}

/// @AC-044 — BR-02: SIGINT during a lookup prints a cancellation notice to stdout and exits 0.
#[cfg(unix)]
#[test]
fn test_ac_044__sigint_during_lookup_prints_notice_and_exits_zero() {
    use std::process::Command as StdCommand;

    let mut server = mockito::Server::new();
    let _slow = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_chunked_body(|w: &mut dyn Write| {
            std::thread::sleep(Duration::from_secs(8));
            w.write_all(LS_BODY.as_bytes())
        })
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = StdCommand::new(env!("CARGO_BIN_EXE_tldr"));
    cmd.envs(isolation_env(cache.path(), &server.url()))
        .env_remove("TLDR_DOWNLOAD_CACHE_LOCATION");
    cmd.arg("ls")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let child = cmd.spawn().expect("spawn tldr");

    std::thread::sleep(Duration::from_secs(2));
    let sent = StdCommand::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .expect("send SIGINT");
    assert!(sent.success(), "kill -INT failed");

    let output = child.wait_with_output().expect("wait for tldr");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("Exited on keyboard interrupt."),
        "stdout was: {stdout:?}"
    );
}
