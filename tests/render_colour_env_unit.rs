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

const LS_PAGE: &str = "# ls\n\n> List directory contents.\n\n- List all files:\n\n`ls -a`\n";

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn scheme(vars: &[(&str, &str)]) -> ColorScheme {
    let _guard = ENV_LOCK.lock().expect("env lock");
    for name in COLOR_VARS {
        std::env::remove_var(name);
    }
    for (name, value) in vars {
        std::env::set_var(name, value);
    }
    let colors = ColorScheme::from_env();
    for name in COLOR_VARS {
        std::env::remove_var(name);
    }
    colors
}

fn render_str(page: &str, colors: &ColorScheme) -> String {
    let mut out = Vec::new();
    render_page(page.as_bytes(), DisplayMode::Short, colors, false, &mut out).expect("render page");
    String::from_utf8(out).expect("utf-8 output")
}

// SGR codes in effect at the first occurrence of `needle`.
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
                _ => codes.push(code.to_string()),
            }
        }
    }
    codes
}

// @AC-024 (BR-20, BR-21): `TLDR_COLOR_EXAMPLE=blue` renders example-description lines in blue
// (SGR 34) instead of the default green (SGR 32).
#[test]
fn test_ac_024__unit__example_colour_env_renders_blue_instead_of_green() {
    let colors = scheme(&[("TLDR_COLOR_EXAMPLE", "blue")]);

    let out = render_str(LS_PAGE, &colors);

    let example = codes_before(&out, "List all files:");
    assert!(
        example.contains(&"34".to_string()),
        "example line not blue: {example:?} in {out:?}"
    );
    assert!(
        !example.contains(&"32".to_string()),
        "example line still green: {example:?} in {out:?}"
    );
}

// @AC-025 (BR-20, BR-21): `TLDR_COLOR_NAME=underline` applies the underline attribute (SGR 4)
// to the page name.
#[test]
fn test_ac_025__unit__name_attribute_env_applies_underline() {
    let colors = scheme(&[("TLDR_COLOR_NAME", "underline")]);

    let out = render_str(LS_PAGE, &colors);

    let name = codes_before(&out, "ls");
    assert!(
        name.contains(&"4".to_string()),
        "name not underlined: {name:?} in {out:?}"
    );
}
