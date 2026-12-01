#![allow(non_snake_case)]

use std::sync::Mutex;

use tldr::render::{render_page, ColorScheme, DisplayMode};

const COLOR_VARS: [&str; 5] = [
    "TLDR_COLOR_NAME",
    "TLDR_COLOR_DESCRIPTION",
    "TLDR_COLOR_EXAMPLE",
    "TLDR_COLOR_COMMAND",
    "TLDR_COLOR_PARAMETER",
];

const OPTION_PAGE: &str =
    "# ls\n\n> List directory contents.\n\n- List files in long format:\n\n`ls -{{[s|l]}}`\n";

static ENV_LOCK: Mutex<()> = Mutex::new(());

// Every element unstyled: each colour variable holds only an unrecognised token, which BR-21 ignores.
fn unstyled_scheme() -> ColorScheme {
    let _guard = ENV_LOCK.lock().expect("env lock");
    for name in COLOR_VARS {
        std::env::set_var(name, "unrecognised");
    }
    let colors = ColorScheme::from_env();
    for name in COLOR_VARS {
        std::env::remove_var(name);
    }
    colors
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
        .map(strip_ansi)
        .collect()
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

// @AC-027:unit (BR-23): in Short mode `{{[s|l]}}` renders as `s` only.
#[test]
fn test_ac_027__unit__short_mode_renders_short_form_only() {
    let lines = render_lines(DisplayMode::Short);

    assert!(
        lines.iter().any(|l| l.trim() == "ls -s"),
        "short form not rendered: {lines:?}"
    );
    assert!(
        !lines.iter().any(|l| l.contains("ls -l")),
        "long form rendered in short mode: {lines:?}"
    );
}

// @AC-028:unit (BR-23): in Long mode `{{[s|l]}}` renders as `l`.
#[test]
fn test_ac_028__unit__long_mode_renders_long_form_only() {
    let lines = render_lines(DisplayMode::Long);

    assert!(
        lines.iter().any(|l| l.trim() == "ls -l"),
        "long form not rendered: {lines:?}"
    );
    assert!(
        !lines.iter().any(|l| l.contains("ls -s")),
        "short form rendered in long mode: {lines:?}"
    );
}

// @AC-029:unit (BR-23): in Both mode `{{[s|l]}}` renders as `s/l`.
#[test]
fn test_ac_029__unit__both_mode_renders_short_slash_long() {
    let lines = render_lines(DisplayMode::Both);

    assert!(
        lines.iter().any(|l| l.trim() == "ls -s/l"),
        "s/l form not rendered: {lines:?}"
    );
}
