use std::io::Write;

use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

pub const VALID_PLATFORMS: &[&str] = &[
    "android", "common", "freebsd", "linux", "netbsd", "openbsd", "osx", "sunos", "windows",
];

pub fn detect_platform() -> &'static str {
    match std::env::consts::OS {
        "android" => "android",
        "freebsd" => "freebsd",
        "linux" => "linux",
        "netbsd" => "netbsd",
        "openbsd" => "openbsd",
        "macos" => "osx",
        "solaris" | "illumos" => "sunos",
        "windows" => "windows",
        _ => "linux",
    }
}

pub fn platform_list(requested: Option<&str>) -> Vec<String> {
    let primary = resolve_primary(requested);
    let mut list = vec![primary.clone()];
    list.extend(
        VALID_PLATFORMS
            .iter()
            .filter(|p| **p != primary && **p != "common")
            .map(|p| p.to_string()),
    );
    if primary != "common" {
        list.push("common".to_string());
    }
    list
}

fn resolve_primary(requested: Option<&str>) -> String {
    if let Some(name) = requested {
        return name.to_string();
    }
    match std::env::var("TLDR_PLATFORM") {
        Ok(value) if VALID_PLATFORMS.contains(&value.as_str()) => value,
        Ok(value) => {
            let _ = print_unrecognised_platform_warning(&value);
            detect_platform().to_string()
        }
        Err(_) => detect_platform().to_string(),
    }
}

fn print_unrecognised_platform_warning(value: &str) -> std::io::Result<()> {
    let mut stderr = StandardStream::stderr(ColorChoice::Always);
    stderr.set_color(ColorSpec::new().set_fg(Some(Color::Yellow)))?;
    writeln!(
        stderr,
        "warning: TLDR_PLATFORM={value} is not a supported platform; using auto-detection"
    )?;
    stderr.reset()?;
    stderr.flush()
}
