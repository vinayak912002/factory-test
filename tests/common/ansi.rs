use assert_cmd::Command;
use regex::Regex;

/// Removes every SGR escape sequence from `output`.
pub fn strip_sgr(output: &str) -> String {
    Regex::new(r"\x1b\[[0-9;]*m")
        .expect("valid regex")
        .replace_all(output, "")
        .into_owned()
}

/// The SGR attributes active where the first occurrence of `text` in `output` begins: the
/// parameters of every escape sequence on that line before `text`, after applying resets.
/// Empty when nothing is active.
pub fn sgr_before(output: &str, text: &str) -> Vec<u32> {
    let idx = output
        .find(text)
        .unwrap_or_else(|| panic!("{text:?} not found in output {output:?}"));
    let line_start = output[..idx].rfind('\n').map_or(0, |i| i + 1);
    let sgr = Regex::new(r"\x1b\[([0-9;]*)m").expect("valid regex");
    let mut active: Vec<u32> = Vec::new();
    for caps in sgr.captures_iter(&output[line_start..idx]) {
        for part in caps[1].split(';') {
            let param = if part.is_empty() {
                0
            } else {
                part.parse::<u32>().expect("numeric SGR")
            };
            if param == 0 {
                active.clear();
            } else {
                active.push(param);
            }
        }
    }
    active
}

/// True when no colour, weight, or other attribute is active.
pub fn is_unstyled(params: &[u32]) -> bool {
    params.is_empty()
}

/// Removes the five `TLDR_COLOR_*` overrides so a test sees the default scheme.
pub fn no_colour_overrides(cmd: &mut Command) {
    for key in [
        "TLDR_COLOR_NAME",
        "TLDR_COLOR_DESCRIPTION",
        "TLDR_COLOR_EXAMPLE",
        "TLDR_COLOR_COMMAND",
        "TLDR_COLOR_PARAMETER",
    ] {
        cmd.env_remove(key);
    }
}
