use assert_cmd::Command;
use mockito::{Matcher, Mock, Server};
use predicates::prelude::*;
use tempfile::TempDir;
use tldr::platform::VALID_PLATFORMS;

const EN_PAGE: &str = "# ls\n\n> English page.\n\n- English:\n\n`ls -english`\n";
const DE_PAGE: &str = "# ls\n\n> Deutsche Seite.\n\n- Deutsch:\n\n`ls -deutsch`\n";
const FR_PAGE: &str = "# ls\n\n> Page francaise.\n\n- Francais:\n\n`ls -francais`\n";

fn tldr(cache: &TempDir, source: &str) -> Command {
    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary is built");
    cmd.env("XDG_CACHE_HOME", cache.path())
        .env("XDG_DATA_DIRS", cache.path())
        .env("TLDR_PAGES_SOURCE_LOCATION", source)
        .env("TLDR_PLATFORM", "linux")
        .env_remove("LANGUAGE")
        .env_remove("LANG")
        .env_remove("LC_ALL");
    cmd
}

// Serves `page` for `ls` in the pages directory `pages{suffix}` on each platform listed in `served`,
// and answers 404 for every other platform. The returned mocks must stay alive for the test.
fn serve_language(server: &mut Server, suffix: &str, served: &[(&str, &str)]) -> Vec<Mock> {
    VALID_PLATFORMS
        .iter()
        .map(|platform| {
            let path = Matcher::Regex(format!(r"^/pages{suffix}/{platform}/ls\.md$"));
            match served.iter().find(|(p, _)| p == platform) {
                Some((_, body)) => server
                    .mock("GET", path)
                    .with_status(200)
                    .with_body(*body)
                    .create(),
                None => server.mock("GET", path).with_status(404).create(),
            }
        })
        .collect()
}

// @AC-020 (BR-18, BR-19): `TLDR_LANGUAGE=de tldr ls` fetches the German page when it exists.
#[test]
fn test_ac_020__german_page_fetched_when_tldr_language_is_de() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let source = format!("{}/pages", server.url());
    let _de = serve_language(&mut server, ".de", &[("common", DE_PAGE)]);
    let _en = serve_language(&mut server, "", &[("common", EN_PAGE)]);

    tldr(&cache, &source)
        .env("TLDR_LANGUAGE", "de")
        .arg("ls")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Deutsche Seite."))
        .stdout(predicate::str::contains("English page.").not());
}

// @AC-021 (BR-18, BR-19): when `ls` has no German page but has an English page, the English page is served.
#[test]
fn test_ac_021__english_page_served_when_language_page_missing() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let source = format!("{}/pages", server.url());
    let _de = serve_language(&mut server, ".de", &[]);
    let _en = serve_language(&mut server, "", &[("common", EN_PAGE)]);

    tldr(&cache, &source)
        .env("TLDR_LANGUAGE", "de")
        .arg("ls")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("English page."));
}

// @AC-022 (BR-18): `tldr --language fr ls` overrides `TLDR_LANGUAGE=de` and shows the French page.
#[test]
fn test_ac_022__language_flag_overrides_env_and_shows_french() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let source = format!("{}/pages", server.url());
    let _fr = serve_language(&mut server, ".fr", &[("common", FR_PAGE)]);
    let _de = serve_language(&mut server, ".de", &[("common", DE_PAGE)]);
    let _en = serve_language(&mut server, "", &[("common", EN_PAGE)]);

    tldr(&cache, &source)
        .env("TLDR_LANGUAGE", "de")
        .args(["--language", "fr", "ls"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Page francaise."))
        .stdout(predicate::str::contains("Deutsche Seite.").not());
}
