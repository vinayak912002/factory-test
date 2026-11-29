mod common;

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

use common::isolate;

/// @AC-022 — BR-18: `tldr --language fr ls` overrides `TLDR_LANGUAGE=de` and renders the French
/// page `ls.fr`; the German page is never requested.
#[test]
fn ac_022__language_flag_overrides_tldr_language() {
    let mut server = mockito::Server::new();
    let french = server
        .mock("GET", "/pages.fr/linux/ls.md")
        .with_status(200)
        .with_body("# ls\n\n> Liste le contenu du dossier.\n\n- Lister les fichiers:\n\n`ls -1`\n")
        .create();
    let _french_common = server
        .mock("GET", "/pages.fr/common/ls.md")
        .with_status(404)
        .create();
    let german = server
        .mock("GET", "/pages.de/linux/ls.md")
        .with_status(200)
        .with_body("# ls\n\n> Verzeichnisinhalte auflisten.\n\n- Dateien auflisten:\n\n`ls -1`\n")
        .expect(0)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &format!("{}/pages", server.url()));
    cmd.env("TLDR_LANGUAGE", "de")
        .args(["--language", "fr", "ls"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Liste le contenu du dossier."))
        .stdout(predicate::str::contains("Verzeichnisinhalte").not());

    french.assert();
    german.assert();
}
