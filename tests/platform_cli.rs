use assert_cmd::Command;
use mockito::{Matcher, Mock, Server};
use predicates::prelude::*;
use tempfile::TempDir;
use tldr::platform::{detect_platform, VALID_PLATFORMS};

const YELLOW: &str = "\x1b[33m";
const DETECTED_PAGE: &str = "# ls\n\n> Detected platform page.\n\n- Detected:\n\n`ls -detected`\n";
const OSX_PAGE: &str = "# ls\n\n> OSX platform page.\n\n- Osx:\n\n`ls -osx`\n";
const WINDOWS_PAGE: &str = "# dir\n\n> Windows platform page.\n\n- Windows:\n\n`dir /windows`\n";
const COMMON_PAGE: &str = "# ls\n\n> Common page.\n\n- Common:\n\n`ls -common`\n";

fn tldr(cache: &TempDir, source: &str) -> Command {
    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary is built");
    cmd.env("XDG_CACHE_HOME", cache.path())
        .env("XDG_DATA_DIRS", cache.path())
        .env("TLDR_PAGES_SOURCE_LOCATION", source)
        .env_remove("TLDR_PLATFORM");
    cmd
}

// Serves `page` for each platform listed in `served` and answers 404 for every other platform.
// The returned mocks must stay alive for the duration of the test.
fn serve_pages(server: &mut Server, command: &str, served: &[(&str, &str)]) -> Vec<Mock> {
    VALID_PLATFORMS
        .iter()
        .map(|platform| {
            let path = Matcher::Regex(format!(r"^/{platform}/{command}\.md$"));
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

// @AC-003 (BR-02, BR-14): when `ls` exists for the detected platform and for `common`, the platform page is shown.
#[test]
fn test_ac_003__platform_page_shown_over_common() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let _mocks = serve_pages(
        &mut server,
        "ls",
        &[(detect_platform(), DETECTED_PAGE), ("common", COMMON_PAGE)],
    );

    tldr(&cache, &server.url())
        .arg("ls")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Detected platform page."))
        .stdout(predicate::str::contains("Common page.").not());
}

// @AC-004 (BR-03): when `ls` exists only for `common`, it is shown with no error and no platform warning on stderr.
#[test]
fn test_ac_004__common_page_shown_without_error_or_warning() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let _mocks = serve_pages(&mut server, "ls", &[("common", COMMON_PAGE)]);

    tldr(&cache, &server.url())
        .arg("ls")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Common page."))
        .stderr(predicate::str::is_empty());
}

// @AC-017 (BR-14): `tldr --platform osx ls` renders the `osx` page and does not render the detected platform's page.
#[test]
fn test_ac_017__platform_flag_looks_up_osx_not_detected() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let mut served = vec![("osx", OSX_PAGE)];
    if detect_platform() != "osx" {
        served.push((detect_platform(), DETECTED_PAGE));
    }
    let _mocks = serve_pages(&mut server, "ls", &served);

    tldr(&cache, &server.url())
        .args(["--platform", "osx", "ls"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("OSX platform page."))
        .stdout(predicate::str::contains("Detected platform page.").not());
}

// @AC-018 (BR-14): `TLDR_PLATFORM=windows tldr dir` resolves to `windows` and renders the `windows` page.
#[test]
fn test_ac_018__env_platform_windows_renders_windows_page() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let mut served = vec![("windows", WINDOWS_PAGE)];
    if detect_platform() != "windows" {
        served.push((detect_platform(), DETECTED_PAGE));
    }
    let _mocks = serve_pages(&mut server, "dir", &served);

    tldr(&cache, &server.url())
        .env("TLDR_PLATFORM", "windows")
        .arg("dir")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Windows platform page."))
        .stdout(predicate::str::contains("Detected platform page.").not());
}

// @AC-019 (BR-16): `TLDR_PLATFORM=invalid_xyz tldr ls` prints a yellow warning on stderr and still renders the detected page.
#[test]
fn test_ac_019__invalid_env_platform_warns_in_yellow_and_proceeds() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let _mocks = serve_pages(&mut server, "ls", &[(detect_platform(), DETECTED_PAGE)]);

    tldr(&cache, &server.url())
        .env("TLDR_PLATFORM", "invalid_xyz")
        .args(["-c", "ls"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("Detected platform page."))
        .stderr(predicate::str::contains(YELLOW));
}

// @AC-045 (BR-15): a page found only on a non-current platform is shown with a warning on stderr naming that platform.
#[test]
fn test_ac_045__page_from_non_current_platform_warns_naming_it() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let (origin, page, description) = if detect_platform() == "osx" {
        ("windows", WINDOWS_PAGE, "Windows platform page.")
    } else {
        ("osx", OSX_PAGE, "OSX platform page.")
    };
    let _mocks = serve_pages(&mut server, "ls", &[(origin, page)]);

    tldr(&cache, &server.url())
        .arg("ls")
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains(description))
        .stderr(predicate::str::contains(origin));
}

// @AC-045 (BR-15): with `--platform osx` given, a page found on that platform prints no origin warning on stderr.
#[test]
fn test_ac_045__explicit_platform_flag_prints_no_origin_warning() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let _mocks = serve_pages(&mut server, "ls", &[("osx", OSX_PAGE)]);

    tldr(&cache, &server.url())
        .args(["--platform", "osx", "ls"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("OSX platform page."))
        .stderr(predicate::str::is_empty());
}

// @AC-046 (BR-17): when `ls` exists for several platforms, a note on stderr names the other platforms that have it.
#[test]
fn test_ac_046__multiple_platforms_with_page_prints_note_listing_others() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let mut platforms = vec!["osx", "windows", detect_platform()];
    platforms.sort();
    platforms.dedup();
    let served: Vec<(&str, &str)> = platforms
        .iter()
        .map(|p| (*p, if *p == "osx" { OSX_PAGE } else { WINDOWS_PAGE }))
        .collect();
    let others: Vec<&str> = platforms.into_iter().filter(|p| *p != "osx").collect();
    let _mocks = serve_pages(&mut server, "ls", &served);

    let mut assertion = tldr(&cache, &server.url())
        .args(["--platform", "osx", "ls"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("OSX platform page."));
    for other in &others {
        assertion = assertion.stderr(predicate::str::contains(*other));
    }
}
