mod common;

use std::sync::Mutex;

use common::ansi::{is_unstyled, sgr_before, strip_sgr};
use tldr::render::{render_page, ColorScheme, DisplayMode};

const COLOUR_VARS: [&str; 5] = [
    "TLDR_COLOR_NAME",
    "TLDR_COLOR_DESCRIPTION",
    "TLDR_COLOR_EXAMPLE",
    "TLDR_COLOR_COMMAND",
    "TLDR_COLOR_PARAMETER",
];

const GIT_COMMIT_PAGE: &str = "# git commit\n\n> Record changes to the repository.\n\n- Commit staged changes with a message:\n\n`git commit -m \"{{message}}\"`\n";

const BACKTICK_PAGE: &str = "# git commit\n\n> Record changes to the repository.\n\n- Commit staged changes with `git add` first:\n\n`git commit -m \"{{message}}\"`\n";

const ESCAPED_BRACES_PAGE: &str =
    "# echo\n\n> Print a literal.\n\n- Print braces:\n\n`echo \\{\\{literal\\}\\}`\n";

const OPTIONS_PAGE: &str =
    "# ls\n\n> List directory contents.\n\n- List files one per line:\n\n`ls -{{[s|l]}}`\n";

/// Serialises the environment changes made by `colours_with`, since the test harness runs
/// tests in one process.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Builds the colour scheme `ColorScheme::from_env` resolves when the five `TLDR_COLOR_*`
/// variables are unset except for `overrides`.
fn colours_with(overrides: &[(&str, &str)]) -> ColorScheme {
    let _guard = ENV_LOCK.lock().expect("env lock");
    for key in COLOUR_VARS {
        std::env::remove_var(key);
    }
    for (key, value) in overrides {
        std::env::set_var(key, value);
    }
    let scheme = ColorScheme::from_env();
    for key in COLOUR_VARS {
        std::env::remove_var(key);
    }
    scheme
}

/// Renders `page` in short mode through `render_page` into a byte buffer.
fn render(page: &str, colors: &ColorScheme, plain: bool) -> String {
    let mut out: Vec<u8> = Vec::new();
    render_page(&mut out, page.as_bytes(), DisplayMode::Short, colors, plain).expect("render page");
    String::from_utf8(out).expect("utf-8 output")
}

/// @AC-016:unit — BR-13: with `plain` set, `render_page` writes the page bytes unchanged and
/// emits no ANSI escape codes.
#[test]
fn test_ac_016__unit__plain_writes_raw_bytes_without_ansi() {
    let mut out: Vec<u8> = Vec::new();
    render_page(
        &mut out,
        GIT_COMMIT_PAGE.as_bytes(),
        DisplayMode::Short,
        &colours_with(&[]),
        true,
    )
    .expect("render page");

    assert_eq!(out, GIT_COMMIT_PAGE.as_bytes());
    assert!(!out.contains(&0x1b), "escape byte in plain output: {out:?}");
}

/// @AC-023:unit — BR-20: the default scheme styles the name bold, leaves the description and
/// `{{parameter}}` text unstyled, makes example lines green, and command lines red.
#[test]
fn test_ac_023__unit__default_scheme_styles_each_line_type() {
    let out = render(GIT_COMMIT_PAGE, &colours_with(&[]), false);

    assert!(
        sgr_before(&out, "git commit").contains(&1),
        "name is not bold: {out:?}"
    );
    assert!(
        is_unstyled(&sgr_before(&out, "Record changes to the repository.")),
        "description is styled: {out:?}"
    );
    assert!(
        sgr_before(&out, "Commit staged changes with a message:").contains(&32),
        "example line is not green: {out:?}"
    );
    assert!(
        sgr_before(&out, "git commit -m").contains(&31),
        "command line is not red: {out:?}"
    );
    assert!(
        is_unstyled(&sgr_before(&out, "{{message}}")),
        "parameter is styled: {out:?}"
    );
}

/// @AC-026:unit — BR-22: a backtick span in an example line is italic yellow, even when
/// `TLDR_COLOR_EXAMPLE` sets another colour.
#[test]
fn test_ac_026__unit__backtick_span_italic_yellow_despite_example_colour() {
    let out = render(
        BACKTICK_PAGE,
        &colours_with(&[("TLDR_COLOR_EXAMPLE", "blue")]),
        false,
    );

    let span = sgr_before(&out, "git add");
    assert!(span.contains(&3), "backtick span is not italic: {out:?}");
    assert!(span.contains(&33), "backtick span is not yellow: {out:?}");
    assert!(
        sgr_before(&out, "Commit staged changes with").contains(&34),
        "TLDR_COLOR_EXAMPLE was not applied to the example text: {out:?}"
    );
}

/// @AC-031:unit — BR-24: `{{parameter}}` text takes the `parameter` colour, and the rest of the
/// command line takes the `command` colour.
#[test]
fn test_ac_031__unit__parameter_and_command_colours_applied_separately() {
    let out = render(
        GIT_COMMIT_PAGE,
        &colours_with(&[
            ("TLDR_COLOR_COMMAND", "green"),
            ("TLDR_COLOR_PARAMETER", "blue"),
        ]),
        false,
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

/// @AC-032:unit — BR-24: `\{\{` and `\}\}` in a command line render as literal `{{` and `}}`,
/// styled as command text rather than as a parameter.
#[test]
fn test_ac_032__unit__escaped_braces_render_as_literal_text() {
    let out = render(
        ESCAPED_BRACES_PAGE,
        &colours_with(&[("TLDR_COLOR_PARAMETER", "blue")]),
        false,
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
    let literal = sgr_before(&out, "{{literal}}");
    assert!(
        !literal.contains(&34),
        "escaped braces styled as a parameter: {out:?}"
    );
    assert!(
        literal.contains(&31),
        "escaped braces not in command colour: {out:?}"
    );
}

/// Renders `OPTIONS_PAGE` through `render_page` in `mode` with the default colours and returns
/// the uncoloured text.
fn render_options(mode: DisplayMode) -> String {
    let mut out: Vec<u8> = Vec::new();
    render_page(
        &mut out,
        OPTIONS_PAGE.as_bytes(),
        mode,
        &colours_with(&[]),
        false,
    )
    .expect("render page");
    strip_sgr(&String::from_utf8(out).expect("utf-8 output"))
}

/// @AC-027:unit — BR-23: in Short mode, `{{[s|l]}}` renders as `s` and the long form and
/// `s/l` pair do not appear.
#[test]
fn test_ac_027__unit__short_mode_renders_short_form() {
    let out = render_options(DisplayMode::Short);

    assert!(out.contains("ls -s"), "short form missing: {out:?}");
    assert!(!out.contains("ls -l"), "long form shown: {out:?}");
    assert!(!out.contains("s/l"), "both forms shown: {out:?}");
    assert!(!out.contains("{{["), "pattern not substituted: {out:?}");
}

/// @AC-028:unit — BR-23: in Long mode, `{{[s|l]}}` renders as `l` and the short form and
/// `s/l` pair do not appear.
#[test]
fn test_ac_028__unit__long_mode_renders_long_form() {
    let out = render_options(DisplayMode::Long);

    assert!(out.contains("ls -l"), "long form missing: {out:?}");
    assert!(!out.contains("ls -s"), "short form shown: {out:?}");
    assert!(!out.contains("s/l"), "both forms shown: {out:?}");
    assert!(!out.contains("{{["), "pattern not substituted: {out:?}");
}

/// @AC-029:unit — BR-23: in Both mode, `{{[s|l]}}` renders as `s/l` and no pattern remains.
#[test]
fn test_ac_029__unit__both_mode_renders_slash_separated_forms() {
    let out = render_options(DisplayMode::Both);

    assert!(
        out.contains("ls -s/l"),
        "both forms not shown as s/l: {out:?}"
    );
    assert!(!out.contains("{{["), "pattern not substituted: {out:?}");
}
