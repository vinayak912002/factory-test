use std::sync::Mutex;

use tldr::platform::{detect_platform, platform_list};

// Tests that set or remove TLDR_PLATFORM share the process environment, so they run one at a time.
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn with_tldr_platform<T>(value: Option<&str>, body: impl FnOnce() -> T) -> T {
    let _guard = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    match value {
        Some(v) => std::env::set_var("TLDR_PLATFORM", v),
        None => std::env::remove_var("TLDR_PLATFORM"),
    }
    let result = body();
    std::env::remove_var("TLDR_PLATFORM");
    result
}

// @AC-017:unit (BR-14): `--platform osx` makes `osx` the first platform looked up, not the detected one.
#[test]
fn test_ac_017__unit__platform_flag_osx_leads_platform_list() {
    with_tldr_platform(None, || {
        let list = platform_list(Some("osx"));
        assert_eq!(list.first().map(String::as_str), Some("osx"));
    });
}

// @AC-017:unit (BR-14): the `--platform` flag takes precedence over `TLDR_PLATFORM`.
#[test]
fn test_ac_017__unit__platform_flag_beats_env_platform() {
    with_tldr_platform(Some("windows"), || {
        let list = platform_list(Some("osx"));
        assert_eq!(list.first().map(String::as_str), Some("osx"));
    });
}

// @AC-018:unit (BR-14): `TLDR_PLATFORM=windows` with no flag makes `windows` the first platform looked up.
#[test]
fn test_ac_018__unit__env_platform_windows_leads_platform_list() {
    with_tldr_platform(Some("windows"), || {
        let list = platform_list(None);
        assert_eq!(list.first().map(String::as_str), Some("windows"));
    });
}

// @AC-019:unit (BR-16): an unrecognised `TLDR_PLATFORM` value makes the auto-detected platform first.
#[test]
fn test_ac_019__unit__invalid_env_platform_falls_back_to_detected() {
    with_tldr_platform(Some("invalid_xyz"), || {
        let list = platform_list(None);
        assert_eq!(list.first().map(String::as_str), Some(detect_platform()));
    });
}
