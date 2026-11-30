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
const LS_PAGE_CRLF: &str =
    "# ls\r\n\r\n> List directory contents.\r\n\r\n- List all files:\r\n\r\n`ls -a`\r\n";
const FIND_PAGE: &str =
    "# find\n\n> Search for files.\n\n- Find files matching `*.md`:\n\n`find . -name \"*.md\"`\n";
const COPY_PAGE: &str =
    "# cp\n\n> Copy files.\n\n- Copy a file:\n\n`cp {{source}} {{destination}}`\n";
const ESCAPED_PAGE: &str =
    "# echo\n\n> Print text.\n\n- Print a literal placeholder:\n\n`echo \\{\\{name\\}\\}`\n";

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

fn render(page: &[u8], colors: &ColorScheme, plain: bool) -> Vec<u8> {
    let mut out = Vec::new();
    render_page(page, DisplayMode::Short, colors, plain, &mut out).expect("render page");
    out
}

fn render_str(page: &str, colors: &ColorScheme) -> String {
    String::from_utf8(render(page.as_bytes(), colors, false)).expect("utf-8 output")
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

// @AC-016:unit (BR-13): with plain=true the output is the raw page bytes with no ANSI codes.
#[test]
fn test_ac_016__unit__plain_outputs_raw_bytes_without_ansi() {
    let colors = scheme(&[]);

    let out = render(LS_PAGE.as_bytes(), &colors, true);

    assert_eq!(out, LS_PAGE.as_bytes());
    assert!(!out.contains(&0x1b), "ANSI escape in plain output");
}

// @AC-023:unit (BR-20): default colours: bold name, unstyled description, green example
// description, red command line.
#[test]
fn test_ac_023__unit__default_styling_per_line_type() {
    let colors = scheme(&[]);

    let out = render_str(LS_PAGE, &colors);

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
        "example not green: {out:?}"
    );
    assert!(
        codes_before(&out, "ls -a").contains(&"31".to_string()),
        "command not red: {out:?}"
    );

    let parameter_out = render_str(COPY_PAGE, &colors);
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

// @AC-026:unit (BR-22): a backtick span in an example line is italic yellow even when
// TLDR_COLOR_EXAMPLE is set.
#[test]
fn test_ac_026__unit__backtick_span_is_italic_yellow_regardless_of_example_colour() {
    let colors = scheme(&[("TLDR_COLOR_EXAMPLE", "blue")]);

    let out = render_str(FIND_PAGE, &colors);

    let span = codes_before(&out, "*.md");
    assert!(span.contains(&"3".to_string()), "span not italic: {span:?}");
    assert!(
        span.contains(&"33".to_string()),
        "span not yellow: {span:?}"
    );
}

// @AC-031:unit (BR-24): {{parameter}} uses the parameter colour; the surrounding command
// text uses the command colour.
#[test]
fn test_ac_031__unit__parameter_styled_with_parameter_colour_and_command_with_command_colour() {
    let colors = scheme(&[
        ("TLDR_COLOR_PARAMETER", "blue"),
        ("TLDR_COLOR_COMMAND", "magenta"),
    ]);

    let out = render_str(COPY_PAGE, &colors);

    assert!(
        codes_before(&out, "source").contains(&"34".to_string()),
        "parameter not blue: {out:?}"
    );
    assert!(
        codes_before(&out, "cp ").contains(&"35".to_string()),
        "command not magenta: {out:?}"
    );
}

// @AC-032:unit (BR-24): escaped braces render as literal {{ and }}, not as parameter markers.
#[test]
fn test_ac_032__unit__escaped_braces_render_as_literal_text() {
    let colors = scheme(&[("TLDR_COLOR_PARAMETER", "blue")]);

    let out = render_str(ESCAPED_PAGE, &colors);

    assert!(
        strip_ansi(&out).contains("echo {{name}}"),
        "literal braces missing: {out:?}"
    );
    assert!(
        !sgr_params(&out).contains(&"34".to_string()),
        "escaped braces styled as parameter: {out:?}"
    );
}

// @AC-052:unit (BR-33): a CRLF page renders exactly like its LF version, with no carriage return.
#[test]
fn test_ac_052__unit__crlf_page_renders_same_bytes_as_lf_without_carriage_return() {
    let colors = scheme(&[]);

    let lf = render(LS_PAGE.as_bytes(), &colors, false);
    let crlf = render(LS_PAGE_CRLF.as_bytes(), &colors, false);

    assert!(
        !crlf.contains(&b'\r'),
        "carriage return in rendered CRLF page"
    );
    assert_eq!(crlf, lf);
}
