mod common;

use assert_cmd::Command;
use tempfile::TempDir;

use common::ansi::{no_colour_overrides, sgr_before};
use common::{isolate, LS_BODY};

/// @AC-024 — BR-20, BR-21: `TLDR_COLOR_EXAMPLE=blue` makes the example-description lines of
/// `tldr ls` blue instead of the default green.
#[test]
fn test_ac_024__colour_env_example_blue_replaces_green() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    no_colour_overrides(&mut cmd);
    cmd.env("TLDR_COLOR_EXAMPLE", "blue");
    let output = cmd.args(["-c", "ls"]).output().expect("run tldr");
    assert!(
        output.status.success(),
        "tldr exited with {:?}",
        output.status
    );
    let out = String::from_utf8(output.stdout).expect("utf-8 output");

    let example = sgr_before(&out, "List files one per line:");
    assert!(example.contains(&34), "example line is not blue: {out:?}");
    assert!(
        !example.contains(&32),
        "example line is still green: {out:?}"
    );

    page.assert();
}

/// @AC-025 — BR-20, BR-21: `TLDR_COLOR_NAME=underline` renders the page name of `tldr ls`
/// with the underline attribute applied.
#[test]
fn test_ac_025__colour_env_name_underline_attribute_applied() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    no_colour_overrides(&mut cmd);
    cmd.env("TLDR_COLOR_NAME", "underline");
    let output = cmd.args(["-c", "ls"]).output().expect("run tldr");
    assert!(
        output.status.success(),
        "tldr exited with {:?}",
        output.status
    );
    let out = String::from_utf8(output.stdout).expect("utf-8 output");

    assert!(
        sgr_before(&out, "ls").contains(&4),
        "name is not underlined: {out:?}"
    );

    page.assert();
}
