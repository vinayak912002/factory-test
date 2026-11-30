#![allow(non_snake_case)]

use tldr::render::{render_page, ColorScheme, DisplayMode, Style};

const OPTION_PAGE: &str =
    "# ls\n\n> List directory contents.\n\n- List files in long format:\n\n`ls -{{[s|l]}}`\n";

fn no_style() -> Style {
    (None, None, Vec::new())
}

// Every element unstyled, so the output carries no ANSI codes and the command line is exact.
fn unstyled_scheme() -> ColorScheme {
    ColorScheme {
        name: no_style(),
        description: no_style(),
        example: no_style(),
        command: no_style(),
        parameter: no_style(),
    }
}

fn render_lines(mode: DisplayMode) -> Vec<String> {
    let mut out = Vec::new();
    render_page(
        OPTION_PAGE.as_bytes(),
        mode,
        &unstyled_scheme(),
        false,
        &mut out,
    )
    .expect("render page");
    String::from_utf8(out)
        .expect("utf-8 output")
        .lines()
        .map(str::to_string)
        .collect()
}

// @AC-027:unit (BR-23): in Short mode `{{[s|l]}}` renders as `s` only.
#[test]
fn test_ac_027__unit__short_mode_renders_short_form_only() {
    let lines = render_lines(DisplayMode::Short);

    assert!(
        lines.iter().any(|l| l == "ls -s"),
        "short form not rendered: {lines:?}"
    );
    assert!(
        !lines.iter().any(|l| l.starts_with("ls -l")),
        "long form rendered in short mode: {lines:?}"
    );
}

// @AC-028:unit (BR-23): in Long mode `{{[s|l]}}` renders as `l`.
#[test]
fn test_ac_028__unit__long_mode_renders_long_form_only() {
    let lines = render_lines(DisplayMode::Long);

    assert!(
        lines.iter().any(|l| l == "ls -l"),
        "long form not rendered: {lines:?}"
    );
    assert!(
        !lines.iter().any(|l| l.starts_with("ls -s")),
        "short form rendered in long mode: {lines:?}"
    );
}

// @AC-029:unit (BR-23): in Both mode `{{[s|l]}}` renders as `s/l`.
#[test]
fn test_ac_029__unit__both_mode_renders_short_slash_long() {
    let lines = render_lines(DisplayMode::Both);

    assert!(
        lines.iter().any(|l| l == "ls -s/l"),
        "s/l form not rendered: {lines:?}"
    );
}
