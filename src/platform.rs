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
