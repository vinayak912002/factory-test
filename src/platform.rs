pub const VALID_PLATFORMS: &[&str] = &[
    "android", "common", "freebsd", "linux", "netbsd", "openbsd", "osx", "sunos", "windows",
];

pub fn detect_platform() -> &'static str {
    match std::env::consts::OS {
        "android" => "android",
        "freebsd" => "freebsd",
        "netbsd" => "netbsd",
        "openbsd" => "openbsd",
        "macos" => "osx",
        "solaris" | "illumos" => "sunos",
        "windows" => "windows",
        _ => "linux",
    }
}

pub fn platform_list(requested: Option<&str>) -> Vec<String> {
    let current = current_platform(requested);
    let mut list = vec![current.clone()];
    list.extend(
        VALID_PLATFORMS
            .iter()
            .filter(|name| **name != current && **name != "common")
            .map(|name| name.to_string()),
    );
    if current != "common" {
        list.push("common".to_string());
    }
    list
}

fn current_platform(requested: Option<&str>) -> String {
    if let Some(name) = requested {
        return name.to_string();
    }
    let Some(value) = std::env::var_os("TLDR_PLATFORM") else {
        return detect_platform().to_string();
    };
    match value.to_str() {
        Some(name) if VALID_PLATFORMS.contains(&name) => name.to_string(),
        _ => {
            eprintln!(
                "\x1b[33mwarning: TLDR_PLATFORM={} is not a recognised platform; using auto-detection\x1b[0m",
                value.to_string_lossy()
            );
            detect_platform().to_string()
        }
    }
}
