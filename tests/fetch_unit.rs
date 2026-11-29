use mockito::Matcher;

use tldr::config::Config;
use tldr::fetch::{build_page_url, PageFetcher};

const LS_BODY: &str = "# ls\n\n> List directory contents.\n";

fn config_with_source(source: &str) -> Config {
    Config {
        use_cache: false,
        max_cache_age: 168,
        pages_source: source.to_string(),
        download_cache: String::new(),
        allow_insecure: false,
        cert_path: None,
        network_enabled: true,
    }
}

/// @BR-26: an `en` page has no language suffix on the source base.
#[test]
fn br_026__english_page_url_has_no_language_suffix() {
    let url = build_page_url("https://pages.example", "linux", "git-commit", "en");
    assert_eq!(url, "https://pages.example/linux/git-commit.md");
}

/// @BR-26: a non-English page appends `.<lang>` to the source base.
#[test]
fn br_026__german_page_url_has_de_suffix() {
    let url = build_page_url("https://pages.example", "linux", "git-commit", "de");
    assert_eq!(url, "https://pages.example.de/linux/git-commit.md");
}

/// @BR-26: the command in the URL is percent-encoded.
#[test]
fn br_026__command_with_spaces_is_percent_encoded() {
    let url = build_page_url("https://pages.example", "linux", "foo bar", "en");
    assert_eq!(url, "https://pages.example/linux/foo%20bar.md");
}

/// @AC-037:unit — BR-25: a request sent through PageFetcher carries a User-Agent beginning with `tldr-rust-client/`.
#[test]
fn ac_037__unit__fetcher_sends_tldr_rust_client_user_agent() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/linux/ls.md")
        .match_header(
            "user-agent",
            Matcher::Regex("^tldr-rust-client/".to_string()),
        )
        .with_status(200)
        .with_body(LS_BODY)
        .create();
    let config = config_with_source(&server.url());
    let fetcher = PageFetcher::new(&config).expect("fetcher builds from config");

    let body = fetcher
        .fetch_page("ls", "linux", "en", &config.pages_source)
        .expect("request with tldr-rust-client User-Agent succeeds");

    assert!(body.is_some(), "mock page was not served");
    page.assert();
}
