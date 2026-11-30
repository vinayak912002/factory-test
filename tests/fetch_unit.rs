use tldr::fetch::build_page_url;

const DEFAULT_SOURCE: &str = "https://raw.githubusercontent.com/tldr-pages/tldr/main/pages";

// @AC-037:unit (BR-26): English pages have no language suffix.
#[test]
fn test_ac_037__unit__english_url_has_no_language_suffix() {
    assert_eq!(
        build_page_url(DEFAULT_SOURCE, "linux", "ls", "en"),
        format!("{DEFAULT_SOURCE}/linux/ls.md")
    );
}

// @AC-037:unit (BR-26): a non-English language adds a `.<lang>` suffix to the source.
#[test]
fn test_ac_037__unit__german_url_has_dot_de_suffix() {
    assert_eq!(
        build_page_url(DEFAULT_SOURCE, "linux", "ls", "de"),
        format!("{DEFAULT_SOURCE}.de/linux/ls.md")
    );
}

// @AC-037:unit (BR-26): the command is percent-encoded in the URL.
#[test]
fn test_ac_037__unit__command_with_spaces_is_percent_encoded() {
    assert_eq!(
        build_page_url(DEFAULT_SOURCE, "common", "tar extract", "en"),
        format!("{DEFAULT_SOURCE}/common/tar%20extract.md")
    );
}

// @AC-035:unit (BR-26): the fetch URL is built from a custom source location.
#[test]
fn test_ac_035__unit__custom_source_builds_fetch_url() {
    assert_eq!(
        build_page_url("http://127.0.0.1:9000/pages", "linux", "ls", "en"),
        "http://127.0.0.1:9000/pages/linux/ls.md"
    );
}
