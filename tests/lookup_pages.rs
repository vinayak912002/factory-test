use assert_cmd::Command;
use mockito::{Matcher, Server};
use predicates::prelude::*;
use tempfile::TempDir;

const LS_PAGE: &str = "# ls\n\n> List directory contents.\n\n- List all files:\n\n`ls -a`\n";
const GIT_COMMIT_PAGE: &str = "# git commit\n\n> Record changes to the repository.\n\n- Commit staged changes:\n\n`git commit`\n";

fn tldr(cache: &TempDir, source: &str) -> Command {
    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary is built");
    cmd.env("XDG_CACHE_HOME", cache.path())
        .env("XDG_DATA_DIRS", cache.path())
        .env("TLDR_PAGES_SOURCE_LOCATION", source);
    cmd
}

// @AC-002 (BR-01, BR-02): `tldr git commit` joins the words as `git-commit`, fetches that page, exits 0.
#[test]
fn test_ac_002__words_join_to_git_commit_page_and_exit_zero() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = server
        .mock(
            "GET",
            Matcher::Regex(r"^/[^/]+/git-commit\.md$".to_string()),
        )
        .with_status(200)
        .with_body(GIT_COMMIT_PAGE)
        .expect_at_least(1)
        .create();

    tldr(&cache, &server.url())
        .args(["git", "commit"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::is_empty().not());

    page.assert();
}

// @AC-005 (BR-04): an unknown page exits 1 with a "not available" message on stderr naming the command.
#[test]
fn test_ac_005__unknown_page_exits_one_with_not_available_message() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    server.mock("GET", Matcher::Any).with_status(404).create();

    tldr(&cache, &server.url())
        .arg("nosuchcmd")
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("not available"))
        .stderr(predicate::str::contains("nosuchcmd"));
}

// @AC-035 (BR-26): `TLDR_PAGES_SOURCE_LOCATION=<custom-url> tldr ls` builds the fetch URL from the custom source.
#[test]
fn test_ac_035__custom_source_location_builds_fetch_url() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = server
        .mock("GET", Matcher::Regex(r"^/pages/[^/]+/ls\.md$".to_string()))
        .with_status(200)
        .with_body(LS_PAGE)
        .expect_at_least(1)
        .create();
    let source = format!("{}/pages/", server.url());

    tldr(&cache, &source).arg("ls").assert().success().code(0);

    page.assert();
}

// @AC-036 (BR-26): `tldr --source <url> ls` overrides the page source URL for that invocation.
#[test]
fn test_ac_036__source_flag_overrides_page_source_for_one_invocation() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = server
        .mock("GET", Matcher::Regex(r"^/[^/]+/ls\.md$".to_string()))
        .with_status(200)
        .with_body(LS_PAGE)
        .expect_at_least(1)
        .create();

    tldr(&cache, "http://127.0.0.1:9")
        .args(["--source", &server.url(), "ls"])
        .assert()
        .success()
        .code(0);

    page.assert();
}

// @AC-037 (BR-25): HTTP requests carry a User-Agent header starting with `tldr-rust-client/`.
#[test]
fn test_ac_037__user_agent_header_starts_with_tldr_rust_client() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = server
        .mock("GET", Matcher::Regex(r"^/[^/]+/ls\.md$".to_string()))
        .match_header(
            "user-agent",
            Matcher::Regex("^tldr-rust-client/".to_string()),
        )
        .with_status(200)
        .with_body(LS_PAGE)
        .expect_at_least(1)
        .create();

    tldr(&cache, &server.url())
        .arg("ls")
        .assert()
        .success()
        .code(0);

    page.assert();
}

// @AC-050 (BR-06): `TLDR_CACHE_MAX_AGE=soon tldr ls` behaves as the default and exits 0 without an error about the value.
#[test]
fn test_ac_050__soon_max_age_renders_page_and_exits_zero() {
    assert_max_age_is_ignored("soon");
}

// @AC-050 (BR-06): `TLDR_CACHE_MAX_AGE=-1 tldr ls` behaves as the default and exits 0 without an error about the value.
#[test]
fn test_ac_050__negative_max_age_renders_page_and_exits_zero() {
    assert_max_age_is_ignored("-1");
}

fn assert_max_age_is_ignored(value: &str) {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = server
        .mock("GET", Matcher::Regex(r"^/[^/]+/ls\.md$".to_string()))
        .with_status(200)
        .with_body(LS_PAGE)
        .expect_at_least(1)
        .create();

    tldr(&cache, &server.url())
        .env("TLDR_CACHE_MAX_AGE", value)
        .arg("ls")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::is_empty().not())
        .stderr(predicate::str::contains("TLDR_CACHE_MAX_AGE").not());

    page.assert();
}
