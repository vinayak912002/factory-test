mod common;

use assert_cmd::Command;
use tempfile::TempDir;

use common::ansi::{no_colour_overrides, sgr_before, strip_sgr};
use common::{isolate, GIT_COMMIT_BODY};

const BACKTICK_PAGE: &str = "# git commit\n\n> Record changes to the repository.\n\n- Commit staged changes with `git add` first:\n\n`git commit -m \"{{message}}\"`\n";

const ESCAPED_BRACES_PAGE: &str =
    "# echo\n\n> Print a literal.\n\n- Print braces:\n\n`echo \\{\\{literal\\}\\}`\n";

/// Runs `tldr -c <args>` against a mock page `/linux/<page>.md` with the given body and
/// the given extra environment, and returns stdout as text.
fn run_colour(page_name: &str, body: &str, args: &[&str], env: &[(&str, &str)]) -> String {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", format!("/linux/{page_name}.md").as_str())
        .with_status(200)
        .with_body(body)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    no_colour_overrides(&mut cmd);
    for (key, value) in env {
        cmd.env(key, value);
    }
    let output = cmd.arg("-c").args(args).output().expect("run tldr");
    assert!(
        output.status.success(),
        "tldr exited with {:?}",
        output.status
    );
    page.assert();
    String::from_utf8(output.stdout).expect("utf-8 output")
}

/// @AC-026 — BR-22: a backtick span in an example line is italic yellow even when
/// `TLDR_COLOR_EXAMPLE` sets another colour.
#[test]
fn test_ac_026__backtick_span_italic_yellow_despite_example_colour() {
    let out = run_colour(
        "git-commit",
        BACKTICK_PAGE,
        &["git", "commit"],
        &[("TLDR_COLOR_EXAMPLE", "blue")],
    );

    let span = sgr_before(&out, "git add");
    assert!(span.contains(&3), "backtick span is not italic: {out:?}");
    assert!(span.contains(&33), "backtick span is not yellow: {out:?}");
    assert!(
        sgr_before(&out, "Commit staged changes with").contains(&34),
        "TLDR_COLOR_EXAMPLE was not applied to the example text: {out:?}"
    );
}

/// @AC-031 — BR-24: `{{parameter}}` text takes the `parameter` colour and the rest of the
/// command line takes the `command` colour.
#[test]
fn test_ac_031__parameter_and_command_colours_applied_separately() {
    let out = run_colour(
        "git-commit",
        GIT_COMMIT_BODY,
        &["git", "commit"],
        &[
            ("TLDR_COLOR_COMMAND", "green"),
            ("TLDR_COLOR_PARAMETER", "blue"),
        ],
    );

    assert!(
        sgr_before(&out, "{{message}}").contains(&34),
        "parameter is not blue: {out:?}"
    );
    let command = sgr_before(&out, "git commit -m");
    assert!(command.contains(&32), "command is not green: {out:?}");
    assert!(
        !command.contains(&31),
        "command still uses the default red: {out:?}"
    );
}

/// @AC-032 — BR-24: `\{\{` and `\}\}` in a command line render as literal `{{` and `}}`, not
/// as parameter markers.
#[test]
fn test_ac_032__escaped_braces_render_as_literal_text() {
    let out = run_colour(
        "echo",
        ESCAPED_BRACES_PAGE,
        &["echo"],
        &[("TLDR_COLOR_PARAMETER", "blue")],
    );

    let plain = strip_sgr(&out);
    assert!(
        plain.contains("echo {{literal}}"),
        "braces not literal: {plain:?}"
    );
    assert!(
        !plain.contains("\\{"),
        "backslash escapes leaked: {plain:?}"
    );
    assert!(
        !sgr_before(&out, "{{literal}}").contains(&34),
        "escaped braces were styled as a parameter: {out:?}"
    );
}
