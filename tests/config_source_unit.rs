use tldr::config::Config;

// @AC-035:unit (BR-26): the source base is TLDR_PAGES_SOURCE_LOCATION with trailing slashes stripped.
#[test]
fn test_ac_035__unit__custom_source_trailing_slashes_are_stripped() {
    std::env::set_var(
        "TLDR_PAGES_SOURCE_LOCATION",
        "http://127.0.0.1:9000/pages//",
    );
    let config = Config::from_env();
    std::env::remove_var("TLDR_PAGES_SOURCE_LOCATION");
    assert_eq!(config.pages_source, "http://127.0.0.1:9000/pages");
}
