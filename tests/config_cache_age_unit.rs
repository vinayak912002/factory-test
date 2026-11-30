use tldr::config::Config;

// @AC-050:unit (BR-06): a TLDR_CACHE_MAX_AGE that is not a whole number of 0 or more
// is ignored and the default of 168 hours is used.
#[test]
fn test_ac_050__unit__invalid_max_age_falls_back_to_168() {
    for value in ["soon", "-1"] {
        std::env::set_var("TLDR_CACHE_MAX_AGE", value);
        let config = Config::from_env();
        std::env::remove_var("TLDR_CACHE_MAX_AGE");
        assert_eq!(config.max_cache_age, 168, "TLDR_CACHE_MAX_AGE={value}");
    }
}
