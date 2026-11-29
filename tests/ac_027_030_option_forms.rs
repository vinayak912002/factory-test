mod common;

use assert_cmd::Command;
use tempfile::TempDir;

use common::ansi::strip_sgr;
use common::isolate;

const OPTIONS_PAGE: &str =
    "# ls\n\n> List directory contents.\n\n- List files one per line:\n\n`ls -{{[s|l]}}`\n";

/// Runs `tldr` with `args` against a mock server serving `OPTIONS_PAGE` for `ls`, with
/// `TLDR_OPTIONS` set to `options_env` when given, and returns the uncoloured stdout.
fn run_ls(args: &[&str], options_env: Option<&str>) -> String {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .with_status(200)
        .with_body(OPTIONS_PAGE)
        .create();
    let cache = TempDir::new().expect("temp cache");

    let mut cmd = Command::cargo_bin("tldr").expect("tldr binary");
    isolate(&mut cmd, cache.path(), &server.url());
    cmd.env_remove("TLDR_OPTIONS");
    if let Some(value) = options_env {
        cmd.env("TLDR_OPTIONS", value);
    }
    let output = cmd.args(args).arg("ls").output().expect("run tldr");
    assert!(
        output.status.success(),
        "tldr exited with {:?}",
        output.status
    );
    page.assert();
    strip_sgr(&String::from_utf8(output.stdout).expect("utf-8 output"))
}

/// @AC-027 — BR-23: `tldr --short-options ls` shows only the short form `s` of `{{[s|l]}}`.
#[test]
fn test_ac_027__short_options_flag_shows_only_short_forms() {
    let out = run_ls(&["--short-options"], None);

    assert!(out.contains("ls -s"), "short form missing: {out:?}");
    assert!(!out.contains("ls -l"), "long form shown: {out:?}");
    assert!(!out.contains("s/l"), "both forms shown: {out:?}");
    assert!(!out.contains("{{["), "pattern not substituted: {out:?}");
}

/// @AC-028 — BR-23: `tldr --long-options ls` shows only the long form `l` of `{{[s|l]}}`.
#[test]
fn test_ac_028__long_options_flag_shows_only_long_forms() {
    let out = run_ls(&["--long-options"], None);

    assert!(out.contains("ls -l"), "long form missing: {out:?}");
    assert!(!out.contains("ls -s"), "short form shown: {out:?}");
    assert!(!out.contains("s/l"), "both forms shown: {out:?}");
    assert!(!out.contains("{{["), "pattern not substituted: {out:?}");
}

/// @AC-029 — BR-23: `TLDR_OPTIONS=both` shows both forms of `{{[s|l]}}` as `s/l`.
#[test]
fn test_ac_029__options_env_both_shows_slash_separated_forms() {
    let out = run_ls(&[], Some("both"));

    assert!(
        out.contains("ls -s/l"),
        "both forms not shown as s/l: {out:?}"
    );
    assert!(!out.contains("{{["), "pattern not substituted: {out:?}");
}

/// @AC-030 — BR-23: passing `--short-options` and `--long-options` together activates `both`
/// mode, which shows the `s/l` forms.
#[test]
fn test_ac_030__both_option_flags_activate_both_mode() {
    let out = run_ls(&["--short-options", "--long-options"], None);

    assert!(
        out.contains("ls -s/l"),
        "both forms not shown as s/l: {out:?}"
    );
    assert!(!out.contains("{{["), "pattern not substituted: {out:?}");
}
