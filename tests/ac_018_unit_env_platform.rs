// Kept in its own test binary: the test mutates a process-wide environment variable.

use tldr::platform::platform_list;

/// @AC-018:unit — BR-14: with `TLDR_PLATFORM=windows` set and no `--platform`, the platform
/// list starts with `windows`.
#[test]
fn ac_018__unit__env_platform_puts_windows_first() {
    std::env::set_var("TLDR_PLATFORM", "windows");
    let list = platform_list(None);

    assert_eq!(list.first().map(String::as_str), Some("windows"));
}
