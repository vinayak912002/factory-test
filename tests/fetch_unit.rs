use tldr::fetch::build_page_url;

/// @AC-037:unit — BR-26: an `en` page has no language suffix on the source base.
#[test]
fn ac_037__unit__english_page_url_has_no_language_suffix() {
    let url = build_page_url("https://pages.example", "linux", "git-commit", "en");
    assert_eq!(url, "https://pages.example/linux/git-commit.md");
}

/// @AC-037:unit — BR-26: a non-English page appends `.<lang>` to the source base.
#[test]
fn ac_037__unit__german_page_url_has_de_suffix() {
    let url = build_page_url("https://pages.example", "linux", "git-commit", "de");
    assert_eq!(url, "https://pages.example.de/linux/git-commit.md");
}

/// @AC-037:unit — BR-26: the command in the URL is percent-encoded.
#[test]
fn ac_037__unit__command_with_spaces_is_percent_encoded() {
    let url = build_page_url("https://pages.example", "linux", "foo bar", "en");
    assert_eq!(url, "https://pages.example/linux/foo%20bar.md");
}
