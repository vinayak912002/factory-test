use std::io::{self, Write};

use termcolor::Color;

const RESET: &[u8] = b"\x1b[0m";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    Short,
    Long,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attribute {
    Bold,
    Underline,
    Reverse,
    Blink,
    Dimmed,
    Hidden,
}

pub type Style = (Option<Color>, Option<Color>, Vec<Attribute>);

#[derive(Debug, Clone)]
pub struct ColorScheme {
    pub name: Style,
    pub description: Style,
    pub example: Style,
    pub command: Style,
    pub parameter: Style,
}

impl ColorScheme {
    pub fn from_env() -> Self {
        Self {
            name: element("TLDR_COLOR_NAME", (None, None, vec![Attribute::Bold])),
            description: element("TLDR_COLOR_DESCRIPTION", (None, None, vec![])),
            example: element("TLDR_COLOR_EXAMPLE", (Some(Color::Green), None, vec![])),
            command: element("TLDR_COLOR_COMMAND", (Some(Color::Red), None, vec![])),
            parameter: element("TLDR_COLOR_PARAMETER", (None, None, vec![])),
        }
    }
}

fn element(var: &str, default: Style) -> Style {
    match std::env::var_os(var) {
        Some(value) => parse_color_env(&value.to_string_lossy()),
        None => default,
    }
}

pub fn parse_color_env(value: &str) -> Style {
    let mut fg = None;
    let mut bg = None;
    let mut attrs = Vec::new();
    for token in value.split_whitespace() {
        if let Some(color) = token.strip_prefix("on_").and_then(named_color) {
            bg = Some(color);
        } else if let Some(color) = named_color(token) {
            fg = Some(color);
        } else if let Some(attr) = attribute(token) {
            attrs.push(attr);
        }
    }
    (fg, bg, attrs)
}

fn named_color(name: &str) -> Option<Color> {
    Some(match name {
        "blue" => Color::Blue,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "cyan" => Color::Cyan,
        "magenta" => Color::Magenta,
        "white" => Color::White,
        "grey" => Color::Ansi256(8),
        "red" => Color::Red,
        _ => return None,
    })
}

fn attribute(token: &str) -> Option<Attribute> {
    Some(match token {
        "reverse" => Attribute::Reverse,
        "blink" => Attribute::Blink,
        "dark" => Attribute::Dimmed,
        "concealed" => Attribute::Hidden,
        "underline" => Attribute::Underline,
        "bold" => Attribute::Bold,
        _ => return None,
    })
}

pub fn render_page(
    page: &[u8],
    mode: DisplayMode,
    colors: &ColorScheme,
    plain: bool,
    out: &mut impl Write,
) -> io::Result<()> {
    if plain {
        return out.write_all(page);
    }
    let text: Vec<u8> = page.iter().copied().filter(|&b| b != b'\r').collect();
    for line in text.split_inclusive(|&b| b == b'\n') {
        let body = line.strip_suffix(b"\n").unwrap_or(line);
        let newline = &line[body.len()..];
        match body.split_first() {
            Some((b'#', rest)) => write_styled(out, &colors.name, drop_space(rest))?,
            Some((b'>', rest)) => write_styled(out, &colors.description, drop_space(rest))?,
            Some((b'-', rest)) => write_example(out, &colors.example, drop_space(rest))?,
            Some((b'`', rest)) => {
                write_command(out, colors, mode, rest.strip_suffix(b"`").unwrap_or(rest))?
            }
            _ => out.write_all(body)?,
        }
        out.write_all(newline)?;
    }
    Ok(())
}

fn drop_space(rest: &[u8]) -> &[u8] {
    rest.strip_prefix(b" ").unwrap_or(rest)
}

fn write_styled(out: &mut impl Write, style: &Style, text: &[u8]) -> io::Result<()> {
    let open = sgr(style);
    out.write_all(open.as_bytes())?;
    out.write_all(text)?;
    if !open.is_empty() {
        out.write_all(RESET)?;
    }
    Ok(())
}

fn write_example(out: &mut impl Write, style: &Style, text: &[u8]) -> io::Result<()> {
    let open = sgr(style);
    out.write_all(open.as_bytes())?;
    for (i, segment) in text.split(|&b| b == b'`').enumerate() {
        if i % 2 == 1 {
            out.write_all(b"\x1b[3;33m")?;
            out.write_all(segment)?;
            out.write_all(b"\x1b[23;39m")?;
            out.write_all(open.as_bytes())?;
        } else {
            out.write_all(segment)?;
        }
    }
    if !open.is_empty() {
        out.write_all(RESET)?;
    }
    Ok(())
}

fn write_command(
    out: &mut impl Write,
    colors: &ColorScheme,
    mode: DisplayMode,
    text: &[u8],
) -> io::Result<()> {
    let open = sgr(&colors.command);
    let parameter = sgr(&colors.parameter);
    out.write_all(open.as_bytes())?;
    let mut rest = text;
    while let Some(&first) = rest.first() {
        if rest.starts_with(b"\\{\\{") || rest.starts_with(b"\\}\\}") {
            out.write_all(&[rest[1], rest[3]])?;
            rest = &rest[4..];
            continue;
        }
        if rest.starts_with(b"{{[") {
            if let Some(end) = find(&rest[3..], b"]}}") {
                if let Some(form) = option_form(&rest[3..3 + end], mode) {
                    out.write_all(&form)?;
                    rest = &rest[3 + end + 3..];
                    continue;
                }
            }
        }
        if rest.starts_with(b"{{") {
            if let Some(end) = find(&rest[2..], b"}}") {
                out.write_all(RESET)?;
                out.write_all(parameter.as_bytes())?;
                out.write_all(&rest[2..2 + end])?;
                out.write_all(RESET)?;
                out.write_all(open.as_bytes())?;
                rest = &rest[2 + end + 2..];
                continue;
            }
        }
        out.write_all(&[first])?;
        rest = &rest[1..];
    }
    if !open.is_empty() {
        out.write_all(RESET)?;
    }
    Ok(())
}

fn option_form(inner: &[u8], mode: DisplayMode) -> Option<Vec<u8>> {
    let bar = inner.iter().position(|&b| b == b'|')?;
    let (short, long) = (&inner[..bar], &inner[bar + 1..]);
    Some(match mode {
        DisplayMode::Short => short.to_vec(),
        DisplayMode::Long => long.to_vec(),
        DisplayMode::Both => [short, b"/", long].concat(),
    })
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn sgr(style: &Style) -> String {
    let codes = style_codes(style);
    if codes.is_empty() {
        String::new()
    } else {
        format!("\x1b[{}m", codes.join(";"))
    }
}

fn style_codes(style: &Style) -> Vec<String> {
    let (fg, bg, attrs) = style;
    let mut codes: Vec<String> = attrs
        .iter()
        .map(|attr| attribute_code(*attr).to_string())
        .collect();
    if let Some(color) = fg {
        codes.push(color_code(*color, 30));
    }
    if let Some(color) = bg {
        codes.push(color_code(*color, 40));
    }
    codes
}

fn attribute_code(attr: Attribute) -> u8 {
    match attr {
        Attribute::Bold => 1,
        Attribute::Dimmed => 2,
        Attribute::Underline => 4,
        Attribute::Blink => 5,
        Attribute::Reverse => 7,
        Attribute::Hidden => 8,
    }
}

fn color_code(color: Color, base: u8) -> String {
    let index = match color {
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
        _ => unreachable!("termcolor::Color has no other variants"),
    };
    (base + index).to_string()
}
