// Kept in its own test binary: the test mutates a process-wide environment variable.

use tldr::platform::{detect_platform, platform_list};

/// @AC-019:unit — BR-16: with `TLDR_PLATFORM=invalid_xyz` set, the platform list starts with
/// the auto-detected platform, so the lookup proceeds without an error.
#[test]
fn ac_019__unit__invalid_env_platform_falls_back_to_detection() {
    std::env::set_var("TLDR_PLATFORM", "invalid_xyz");
    let list = platform_list(None);

    assert_eq!(list.first().map(String::as_str), Some(detect_platform()));
}
