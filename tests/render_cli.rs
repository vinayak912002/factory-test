#![allow(non_snake_case)]

use std::fs;

use assert_cmd::Command;
use mockito::{Matcher, Server};
use predicates::prelude::*;
use tempfile::TempDir;

const LS_PAGE: &str = "# ls\n\n> List directory contents.\n\n- List all files:\n\n`ls -a`\n";
const LS_PAGE_CRLF: &str =
    "# ls\r\n\r\n> List directory contents.\r\n\r\n- List all files:\r\n\r\n`ls -a`\r\n";
const FIND_PAGE: &str =
    "# find\n\n> Search for files.\n\n- Find files matching `*.md`:\n\n`find . -name \"*.md\"`\n";
const COPY_PAGE: &str =
    "# cp\n\n> Copy files.\n\n- Copy a file:\n\n`cp {{source}} {{destination}}`\n";
const ESCAPED_PAGE: &str =
    "# echo\n\n> Print text.\n\n- Print a literal placeholder:\n\n`echo \\{\\{name\\}\\}`\n";

fn tldr(cache: &TempDir, source: &str) -> Command {
    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary is built");
    cmd.env("XDG_CACHE_HOME", cache.path())
        .env("XDG_DATA_DIRS", cache.path())
        .env("TLDR_PAGES_SOURCE_LOCATION", source)
        .env("TLDR_LANGUAGE", "en");
    cmd
}

fn serve_page(server: &mut Server, body: &str) -> mockito::Mock {
    server
        .mock("GET", Matcher::Regex(r"^/[^/]+/ls\.md$".to_string()))
        .with_status(200)
        .with_body(body)
        .expect_at_least(1)
        .create()
}

fn write_page(dir: &TempDir, name: &str, body: &str) {
    fs::write(dir.path().join(name), body).expect("write page");
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for d in chars.by_ref() {
                if d == 'm' {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn sgr_params(out: &str) -> Vec<String> {
    out.split("\x1b[")
        .skip(1)
        .filter_map(|piece| piece.split_once('m').map(|(params, _)| params.to_string()))
        .flat_map(|params| params.split(';').map(str::to_string).collect::<Vec<_>>())
        .collect()
}

fn is_fg(code: &str) -> bool {
    matches!(code.parse::<u8>(), Ok(30..=37 | 90..=97))
}

// SGR codes in effect at the first occurrence of `needle`: every code set since the last reset,
// where 39 clears the foreground colour, 22 clears bold and 23 clears italic.
fn codes_before(out: &str, needle: &str) -> Vec<String> {
    let end = out
        .find(needle)
        .unwrap_or_else(|| panic!("{needle:?} not in output:\n{out}"));
    let mut codes: Vec<String> = Vec::new();
    for piece in out[..end].split("\x1b[").skip(1) {
        let Some((params, _)) = piece.split_once('m') else {
            continue;
        };
        if !params.chars().all(|c| c.is_ascii_digit() || c == ';') {
            continue;
        }
        if params.is_empty() {
            codes.clear();
        }
        for code in params.split(';') {
            match code {
                "" | "0" => codes.clear(),
                "39" => codes.retain(|c| !is_fg(c)),
                "22" => codes.retain(|c| c != "1" && c != "2"),
                "23" => codes.retain(|c| c != "3"),
                _ => codes.push(code.to_string()),
            }
        }
    }
    codes
}

// @AC-014 (BR-12): `tldr --render ./testpage.md` renders the local file to stdout and exits 0.
#[test]
fn test_ac_014__render_local_file_prints_page_and_exits_zero() {
    let dir = TempDir::new().expect("temp dir");
    write_page(&dir, "testpage.md", LS_PAGE);

    Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .current_dir(dir.path())
        .args(["--render", "./testpage.md"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("List directory contents."))
        .stdout(predicate::str::contains("ls -a"));
}

// @AC-015 (BR-12): `tldr --render ./missing.md` exits 1 with a "no such file" message.
#[test]
fn test_ac_015__render_missing_file_exits_one_with_no_such_file() {
    let dir = TempDir::new().expect("temp dir");

    let output = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .current_dir(dir.path())
        .args(["--render", "./missing.md"])
        .assert()
        .failure()
        .code(1)
        .get_output()
        .clone();
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        predicate::str::is_match(r"(?i)no such file")
            .expect("valid regex")
            .eval(&combined),
        "no 'no such file' message on stdout or stderr: {combined:?}"
    );
}

// @AC-016 (BR-13): `tldr --markdown ls` prints the raw Markdown bytes with no ANSI escape codes.
#[test]
fn test_ac_016__markdown_prints_raw_bytes_without_ansi() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = serve_page(&mut server, LS_PAGE);

    let output = tldr(&cache, &server.url())
        .args(["--markdown", "ls"])
        .assert()
        .success()
        .code(0)
        .get_output()
        .stdout
        .clone();

    page.assert();
    assert_eq!(output, LS_PAGE.as_bytes());
    assert!(
        !output.contains(&0x1b),
        "ANSI escape in raw markdown output"
    );
}

// @AC-023 (BR-20): default rendered output: bold name, unstyled description, green example
// description, red command line.
#[test]
fn test_ac_023__default_styling_per_line_type() {
    let dir = TempDir::new().expect("temp dir");
    write_page(&dir, "ls.md", LS_PAGE);

    let output = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .current_dir(dir.path())
        .args(["-c", "--render", "./ls.md"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(output).expect("utf-8 output");

    assert!(
        codes_before(&out, "ls").contains(&"1".to_string()),
        "name not bold: {out:?}"
    );
    let description = codes_before(&out, "List directory contents.");
    assert!(
        !description
            .iter()
            .any(|c| matches!(c.as_str(), "31" | "32" | "33" | "34" | "35" | "36" | "37")),
        "description coloured: {description:?}"
    );
    assert!(
        codes_before(&out, "List all files:").contains(&"32".to_string()),
        "example not green"
    );
    assert!(
        codes_before(&out, "ls -a").contains(&"31".to_string()),
        "command not red"
    );

    write_page(&dir, "cp.md", COPY_PAGE);
    let output = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .current_dir(dir.path())
        .args(["-c", "--render", "./cp.md"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let parameter_out = String::from_utf8(output).expect("utf-8 output");
    let parameter = codes_before(&parameter_out, "source");
    assert!(
        !parameter.iter().any(|c| matches!(
            c.as_str(),
            "30" | "31" | "32" | "33" | "34" | "35" | "36" | "37"
        )),
        "parameter coloured by default: {parameter:?}"
    );
    assert!(
        !parameter.iter().any(|c| is_fg(c)),
        "parameter has a foreground colour code by default: {parameter:?}"
    );
}

// @AC-026 (BR-22): inline backtick span in an example line is italic yellow, even when
// TLDR_COLOR_EXAMPLE is set.
#[test]
fn test_ac_026__backtick_span_is_italic_yellow_regardless_of_example_colour() {
    let dir = TempDir::new().expect("temp dir");
    write_page(&dir, "find.md", FIND_PAGE);

    let output = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .env("TLDR_COLOR_EXAMPLE", "blue")
        .current_dir(dir.path())
        .args(["-c", "--render", "./find.md"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(output).expect("utf-8 output");

    let span = codes_before(&out, "*.md");
    assert!(span.contains(&"3".to_string()), "span not italic: {span:?}");
    assert!(
        span.contains(&"33".to_string()),
        "span not yellow: {span:?}"
    );
}

// @AC-031 (BR-24): {{parameter}} is styled with the parameter colour; the surrounding
// command text uses the command colour.
#[test]
fn test_ac_031__parameter_styled_with_parameter_colour_and_command_with_command_colour() {
    let dir = TempDir::new().expect("temp dir");
    write_page(&dir, "cp.md", COPY_PAGE);

    let output = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .env("TLDR_COLOR_PARAMETER", "blue")
        .env("TLDR_COLOR_COMMAND", "magenta")
        .current_dir(dir.path())
        .args(["-c", "--render", "./cp.md"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(output).expect("utf-8 output");

    assert!(
        codes_before(&out, "source").contains(&"34".to_string()),
        "parameter not blue: {out:?}"
    );
    assert!(
        codes_before(&out, "cp ").contains(&"35".to_string()),
        "command not magenta: {out:?}"
    );
}

// @AC-032 (BR-24): escaped braces in a command line render as literal {{ and }}, not as
// parameter markers.
#[test]
fn test_ac_032__escaped_braces_render_as_literal_text() {
    let dir = TempDir::new().expect("temp dir");
    write_page(&dir, "echo.md", ESCAPED_PAGE);

    let output = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .env("TLDR_COLOR_PARAMETER", "blue")
        .current_dir(dir.path())
        .args(["-c", "--render", "./echo.md"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let out = String::from_utf8(output).expect("utf-8 output");

    assert!(
        strip_ansi(&out).contains("echo {{name}}"),
        "literal braces missing: {out:?}"
    );
    assert!(
        !sgr_params(&out).contains(&"34".to_string()),
        "escaped braces styled as parameter: {out:?}"
    );
}

// @AC-047 (BR-20): `tldr -c ls` produces ANSI escape codes even when stdout is not a TTY.
#[test]
fn test_ac_047__force_colour_emits_ansi_when_stdout_is_not_a_tty() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = serve_page(&mut server, LS_PAGE);

    tldr(&cache, &server.url())
        .args(["-c", "ls"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("\x1b["));

    page.assert();
}

// @AC-052 (BR-33): a CRLF page renders with no carriage return and exactly like its LF version.
#[test]
fn test_ac_052__crlf_page_renders_without_carriage_returns() {
    let dir = TempDir::new().expect("temp dir");
    write_page(&dir, "lf.md", LS_PAGE);
    write_page(&dir, "crlf.md", LS_PAGE_CRLF);

    let lf = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .current_dir(dir.path())
        .args(["--render", "./lf.md"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let crlf = Command::cargo_bin("tldr")
        .expect("tldr binary is built")
        .current_dir(dir.path())
        .args(["--render", "./crlf.md"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    assert!(
        !crlf.contains(&b'\r'),
        "carriage return in rendered CRLF page"
    );
    assert_eq!(crlf, lf);
}
