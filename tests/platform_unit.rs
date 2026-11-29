use tldr::platform::platform_list;

/// @AC-017:unit — BR-14: `platform_list(Some("osx"))` starts with `osx`, so the requested
/// platform is looked up before the auto-detected one, and `common` is last.
#[test]
fn ac_017__unit__platform_flag_puts_requested_platform_first() {
    let list = platform_list(Some("osx"));

    assert_eq!(list.first().map(String::as_str), Some("osx"));
    assert_eq!(list.last().map(String::as_str), Some("common"));
}
