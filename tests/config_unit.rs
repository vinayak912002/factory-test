// Kept in its own test binary: the test mutates a process-wide environment variable.

use tldr::config::Config;
use tldr::fetch::PageFetcher;

/// @AC-035:unit — BR-26: the source base is TLDR_PAGES_SOURCE_LOCATION with trailing slashes stripped,
/// so the fetch URL is built from the custom source.
#[test]
fn ac_035__unit__custom_source_builds_fetch_url_without_trailing_slashes() {
    let mut server = mockito::Server::new();
    let page = server
        .mock("GET", "/pages/linux/ls.md")
        .with_status(200)
        .with_body("# ls\n")
        .create();

    std::env::set_var(
        "TLDR_PAGES_SOURCE_LOCATION",
        format!("{}/pages///", server.url()),
    );
    let config = Config::from_env();
    let fetcher = PageFetcher::new(&config).expect("fetcher builds from config");
    let result = fetcher.fetch_page("ls", "linux", "en", &config.pages_source);

    assert!(result.is_ok(), "fetch from custom source failed");
    page.assert();
}
