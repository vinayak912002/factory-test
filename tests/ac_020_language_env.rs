mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::isolate;

/// @AC-020 — BR-18, BR-19: `TLDR_LANGUAGE=de tldr ls` fetches the German page `ls.de` for the
/// platform (`{source}.de/linux/ls.md`) and renders it, without using the English page.
#[test]
fn ac_020__tldr_language_de_fetches_german_page() {
    let mut server = mockito::Server::new();
    let german = server
        .mock("GET", "/pages.de/linux/ls.md")
        .with_status(200)
        .with_body("# ls\n\n> Verzeichnisinhalte auflisten.\n\n- Dateien auflisten:\n\n`ls -1`\n")
        .create();
    let _german_common = server
        .mock("GET", "/pages.de/common/ls.md")
        .with_status(404)
        .create();
    let english = server
        .mock("GET", "/pages/linux/ls.md")
        .with_status(200)
        .with_body("# ls\n\n> English listing.\n\n- List files:\n\n`ls -1`\n")
        .expect(0)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &format!("{}/pages", server.url()));
    cmd.env("TLDR_LANGUAGE", "de")
        .arg("ls")
        .assert()
        .success()
        .stdout(predicate::str::contains("Verzeichnisinhalte auflisten."))
        .stdout(predicate::str::contains("English listing.").not());

    german.assert();
    english.assert();
}
