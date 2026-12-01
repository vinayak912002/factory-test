#![allow(non_snake_case)]

use assert_cmd::Command;
use mockito::{Matcher, Server};
use predicates::prelude::*;
use tempfile::TempDir;

const OPTION_PAGE: &str =
    "# ls\n\n> List directory contents.\n\n- List files in long format:\n\n`ls -{{[s|l]}}`\n";

fn tldr(cache: &TempDir, source: &str) -> Command {
    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary is built");
    cmd.env("XDG_CACHE_HOME", cache.path())
        .env("XDG_DATA_DIRS", cache.path())
        .env("TLDR_PAGES_SOURCE_LOCATION", source)
        .env("TLDR_LANGUAGE", "en")
        .env_remove("TLDR_OPTIONS");
    cmd
}

fn serve_option_page(server: &mut Server) -> mockito::Mock {
    server
        .mock("GET", Matcher::Regex(r"^/[^/]+/ls\.md$".to_string()))
        .with_status(200)
        .with_body(OPTION_PAGE)
        .expect_at_least(1)
        .create()
}

// @AC-027 (BR-23): `tldr --short-options ls` shows only the short form `s` of `{{[s|l]}}`.
#[test]
fn test_ac_027__short_options_flag_shows_only_short_forms() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = serve_option_page(&mut server);

    tldr(&cache, &server.url())
        .args(["--short-options", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ls -s"))
        .stdout(predicate::str::contains("ls -l").not())
        .stdout(predicate::str::contains("s/l").not());
    page.assert();
}

// @AC-028 (BR-23): `tldr --long-options ls` shows only the long form `l` of `{{[s|l]}}`.
#[test]
fn test_ac_028__long_options_flag_shows_only_long_forms() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = serve_option_page(&mut server);

    tldr(&cache, &server.url())
        .args(["--long-options", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ls -l"))
        .stdout(predicate::str::contains("ls -s").not());
    page.assert();
}

// @AC-029 (BR-23): `TLDR_OPTIONS=both tldr ls` shows both forms as `s/l`.
#[test]
fn test_ac_029__options_env_both_shows_short_slash_long() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = serve_option_page(&mut server);

    tldr(&cache, &server.url())
        .env("TLDR_OPTIONS", "both")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("ls -s/l"));
    page.assert();
}

// @AC-030 (BR-23): `tldr --short-options --long-options ls` activates both mode and shows `s/l`.
#[test]
fn test_ac_030__both_option_flags_activate_both_mode() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = serve_option_page(&mut server);

    tldr(&cache, &server.url())
        .args(["--short-options", "--long-options", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("ls -s/l"));
    page.assert();
}
