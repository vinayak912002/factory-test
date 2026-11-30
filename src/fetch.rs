use std::time::Duration;

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

use crate::config::Config;

const TIMEOUT: Duration = Duration::from_secs(10);

const COMMAND_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub fn build_page_url(source: &str, platform: &str, command: &str, language: &str) -> String {
    let lang_suffix = if language.is_empty() || language == "en" {
        String::new()
    } else {
        format!(".{language}")
    };
    let encoded = utf8_percent_encode(command, COMMAND_ENCODE_SET).to_string();
    format!("{source}{lang_suffix}/{platform}/{encoded}.md")
}

pub struct PageFetcher {
    client: reqwest::blocking::Client,
}

impl PageFetcher {
    pub fn new(_config: &Config) -> anyhow::Result<Self> {
        let client = reqwest::blocking::Client::builder()
            .user_agent(concat!("tldr-rust-client/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(TIMEOUT)
            .build()?;
        Ok(Self { client })
    }

    pub fn fetch_page(
        &self,
        command: &str,
        platform: &str,
        language: &str,
        source: &str,
    ) -> anyhow::Result<Option<Vec<u8>>> {
        let url = build_page_url(source, platform, command, language);
        let response = self.client.get(url).timeout(TIMEOUT).send()?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let bytes = response.error_for_status()?.bytes()?;
        Ok(Some(bytes.to_vec()))
    }
}
