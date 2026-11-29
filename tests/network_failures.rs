mod common;

use std::io::Write;
use std::time::Duration;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::{isolate, LS_BODY};

/// @AC-038 — BR-25, BR-29: a request slower than the 10-second timeout exits 1 with a network-error message.
#[test]
fn test_ac_038__request_over_ten_seconds_exits_one_with_network_error() {
    let mut server = mockito::Server::new();
    let _slow = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_chunked_body(|w: &mut dyn Write| {
            std::thread::sleep(Duration::from_secs(12));
            w.write_all(LS_BODY.as_bytes())
        })
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.arg("ls")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("List directory contents.").not())
        .stderr(predicate::str::is_empty().not())
        .stderr(predicate::str::contains("not available").not())
        .stderr(predicate::str::is_match("(?i)network|fetch").expect("valid regex"));
}
