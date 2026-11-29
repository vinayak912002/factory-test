use std::borrow::Cow;
use std::io::{self, Write};

use termcolor::Color;

const ESC: &str = "\x1b[";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    Short,
    Long,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribute {
    Reverse,
    Blink,
    Dark,
    Concealed,
    Underline,
    Bold,
}

pub type Style = (Option<Color>, Option<Color>, Vec<Attribute>);

#[derive(Debug, Clone, PartialEq)]
pub struct ColorScheme {
    pub name: Style,
    pub description: Style,
    pub example: Style,
    pub command: Style,
    pub parameter: Style,
}

const FOREGROUNDS: [(&str, Color); 8] = [
    ("blue", Color::Blue),
    ("green", Color::Green),
    ("yellow", Color::Yellow),
    ("cyan", Color::Cyan),
    ("magenta", Color::Magenta),
    ("white", Color::White),
    ("grey", Color::Ansi256(8)),
    ("red", Color::Red),
];

const ATTRIBUTES: [(&str, Attribute); 6] = [
    ("reverse", Attribute::Reverse),
    ("blink", Attribute::Blink),
    ("dark", Attribute::Dark),
    ("concealed", Attribute::Concealed),
    ("underline", Attribute::Underline),
    ("bold", Attribute::Bold),
];

impl ColorScheme {
    pub fn from_env() -> Self {
        Self {
            name: env_style("TLDR_COLOR_NAME", (None, None, vec![Attribute::Bold])),
            description: env_style("TLDR_COLOR_DESCRIPTION", (None, None, Vec::new())),
            example: env_style("TLDR_COLOR_EXAMPLE", (Some(Color::Green), None, Vec::new())),
            command: env_style("TLDR_COLOR_COMMAND", (Some(Color::Red), None, Vec::new())),
            parameter: env_style("TLDR_COLOR_PARAMETER", (None, None, Vec::new())),
        }
    }
}

fn env_style(var: &str, default: Style) -> Style {
    match std::env::var(var) {
        Ok(value) => parse_color_env(&value),
        Err(_) => default,
    }
}

pub fn parse_color_env(value: &str) -> Style {
    let mut fg = None;
    let mut bg = None;
    let mut attrs = Vec::new();
    for token in value.split_whitespace() {
        if let Some(color) = named_colour(token) {
            fg = Some(color);
        } else if let Some(color) = token.strip_prefix("on_").and_then(named_colour) {
            bg = Some(color);
        } else if let Some((_, attr)) = ATTRIBUTES.iter().find(|(name, _)| *name == token) {
            attrs.push(*attr);
        }
    }
    (fg, bg, attrs)
}

fn named_colour(name: &str) -> Option<Color> {
    FOREGROUNDS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, color)| *color)
}

fn open(out: &mut impl Write, style: &Style) -> io::Result<bool> {
    let (fg, bg, attrs) = style;
    let mut codes: Vec<String> = attrs
        .iter()
        .map(|attr| attribute_code(*attr).to_string())
        .collect();
    if let Some(color) = fg {
        codes.push(colour_code(*color, false));
    }
    if let Some(color) = bg {
        codes.push(colour_code(*color, true));
    }
    if codes.is_empty() {
        return Ok(false);
    }
    write!(out, "{ESC}{}m", codes.join(";"))?;
    Ok(true)
}

fn reset(out: &mut impl Write) -> io::Result<()> {
    write!(out, "{ESC}0m")
}

fn close(out: &mut impl Write, active: bool) -> io::Result<()> {
    if active {
        reset(out)?;
    }
    Ok(())
}

fn attribute_code(attr: Attribute) -> u8 {
    match attr {
        Attribute::Bold => 1,
        Attribute::Dark => 2,
        Attribute::Underline => 4,
        Attribute::Blink => 5,
        Attribute::Reverse => 7,
        Attribute::Concealed => 8,
    }
}

fn colour_code(color: Color, background: bool) -> String {
    let base: u8 = if background { 40 } else { 30 };
    let offset = match color {
        Color::Black => 0,
        Color::Red => 1,
        Color::Green => 2,
        Color::Yellow => 3,
        Color::Blue => 4,
        Color::Magenta => 5,
        Color::Cyan => 6,
        Color::White => 7,
        Color::Ansi256(n) => return format!("{};5;{n}", base + 8),
        Color::Rgb(r, g, b) => return format!("{};2;{r};{g};{b}", base + 8),
        _ => unreachable!("colour not produced by parse_color_env"),
    };
    (base + offset).to_string()
}

pub fn render_page(
    out: &mut impl Write,
    page: &[u8],
    mode: DisplayMode,
    colors: &ColorScheme,
    plain: bool,
) -> io::Result<()> {
    if plain {
        return out.write_all(page);
    }
    for line in page.split_inclusive(|&b| b == b'\n') {
        let (body, newline): (&[u8], &[u8]) = match line.strip_suffix(b"\n") {
            Some(body) => (body, b"\n"),
            None => (line, b""),
        };
        if let Some(text) = body.strip_prefix(b"# ") {
            styled(out, &substitute_options(text, mode), &colors.name)?;
        } else if let Some(text) = body.strip_prefix(b"> ") {
            styled(out, &substitute_options(text, mode), &colors.description)?;
        } else if let Some(text) = body.strip_prefix(b"- ") {
            example_line(out, &substitute_options(text, mode), &colors.example)?;
        } else if let Some(text) = body.strip_prefix(b"`") {
            let text = text.strip_suffix(b"`").unwrap_or(text);
            command_line(out, &substitute_options(text, mode), colors)?;
        } else {
            out.write_all(&substitute_options(body, mode))?;
        }
        out.write_all(newline)?;
    }
    Ok(())
}

/// Replaces each well-formed `{{[short|long]}}` span with its form for `mode`.
fn substitute_options(text: &[u8], mode: DisplayMode) -> Cow<'_, [u8]> {
    if find(text, b"{{[").is_none() {
        return Cow::Borrowed(text);
    }
    let mut out = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = find(rest, b"{{[") {
        out.extend_from_slice(&rest[..start]);
        let body = &rest[start + 3..];
        match option_span(body) {
            Some((short, long, len)) => {
                match mode {
                    DisplayMode::Short => out.extend_from_slice(short),
                    DisplayMode::Long => out.extend_from_slice(long),
                    DisplayMode::Both => {
                        out.extend_from_slice(short);
                        out.push(b'/');
                        out.extend_from_slice(long);
                    }
                }
                rest = &body[len..];
            }
            None => {
                out.extend_from_slice(b"{{[");
                rest = body;
            }
        }
    }
    out.extend_from_slice(rest);
    Cow::Owned(out)
}

/// Parses `short|long]}}` at the start of `body`, returning both forms and the length consumed.
fn option_span(body: &[u8]) -> Option<(&[u8], &[u8], usize)> {
    let end = find(body, b"]}}")?;
    let inner = &body[..end];
    if inner.iter().any(|&b| b == b'{' || b == b'[') {
        return None;
    }
    let bar = inner.iter().position(|&b| b == b'|')?;
    Some((&inner[..bar], &inner[bar + 1..], end + 3))
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn styled(out: &mut impl Write, text: &[u8], style: &Style) -> io::Result<()> {
    let active = open(out, style)?;
    out.write_all(text)?;
    close(out, active)
}

fn example_line(out: &mut impl Write, text: &[u8], style: &Style) -> io::Result<()> {
    let mut active = open(out, style)?;
    let mut rest = text;
    while let Some(start) = rest.iter().position(|&b| b == b'`') {
        let after = &rest[start + 1..];
        let Some(end) = after.iter().position(|&b| b == b'`') else {
            break;
        };
        out.write_all(&rest[..start])?;
        close(out, active)?;
        write!(out, "{ESC}3;33m")?;
        out.write_all(&after[..end])?;
        reset(out)?;
        active = open(out, style)?;
        rest = &after[end + 1..];
    }
    out.write_all(rest)?;
    close(out, active)
}

fn command_line(out: &mut impl Write, text: &[u8], colors: &ColorScheme) -> io::Result<()> {
    let mut active = open(out, &colors.command)?;
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix(b"\\{\\{") {
            out.write_all(b"{{")?;
            rest = tail;
        } else if let Some(tail) = rest.strip_prefix(b"\\}\\}") {
            out.write_all(b"}}")?;
            rest = tail;
        } else if let Some(end) = parameter_end(rest) {
            close(out, active)?;
            let parameter_active = open(out, &colors.parameter)?;
            out.write_all(&rest[..end])?;
            close(out, parameter_active)?;
            active = open(out, &colors.command)?;
            rest = &rest[end..];
        } else {
            let next = rest[1..]
                .iter()
                .position(|&b| b == b'{' || b == b'\\')
                .map_or(rest.len(), |i| i + 1);
            out.write_all(&rest[..next])?;
            rest = &rest[next..];
        }
    }
    close(out, active)
}

/// Length of a leading `{{...}}` parameter, or `None` when `rest` does not start with one.
fn parameter_end(rest: &[u8]) -> Option<usize> {
    let body = rest.strip_prefix(b"{{")?;
    let close = body.windows(2).position(|w| w == b"}}")?;
    Some(close + 4)
}
