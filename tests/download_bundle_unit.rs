#![allow(non_snake_case)]

use mockito::Server;
use tldr::config::Config;
use tldr::fetch::PageFetcher;

// @AC-053:unit (BR-34): a language bundle that answers HTTP 404 is reported as a missing bundle
// (`Ok(None)`), not as a network error, so `--update` can warn and carry on with other languages.
#[test]
fn test_ac_053__unit__missing_bundle_404_is_reported_as_none_not_error() {
    let mut server = Server::new();
    let missing = server
        .mock("GET", "/tldr-pages.de.zip")
        .with_status(404)
        .expect(1)
        .create();
    let fetcher = PageFetcher::new(&Config::from_env()).expect("build page fetcher");

    let outcome = fetcher
        .download_bundle("de", &format!("{}/tldr-pages.de.zip", server.url()))
        .expect("BR-34: HTTP 404 for a bundle is not a network error");

    missing.assert();
    assert_eq!(
        outcome, None,
        "BR-34: a bundle that answers 404 is a missing bundle, reported as Ok(None)"
    );
}
