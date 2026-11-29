use std::io::Write;
use std::time::Duration;

use anyhow::{bail, Context};
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use reqwest::StatusCode;
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

use crate::config::Config;

const TIMEOUT: Duration = Duration::from_secs(10);

const COMMAND_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub fn build_page_url(source: &str, platform: &str, command: &str, language: &str) -> String {
    let encoded = utf8_percent_encode(command, COMMAND_ENCODE_SET);
    if language.is_empty() || language == "en" {
        format!("{source}/{platform}/{encoded}.md")
    } else {
        format!("{source}.{language}/{platform}/{encoded}.md")
    }
}

fn print_insecure_warning() -> anyhow::Result<()> {
    let mut stderr = StandardStream::stderr(ColorChoice::Always);
    stderr.set_color(ColorSpec::new().set_fg(Some(Color::Yellow)))?;
    writeln!(
        stderr,
        "warning: TLDR_ALLOW_INSECURE is set; TLS certificate and hostname verification are disabled"
    )?;
    stderr.reset()?;
    Ok(())
}

pub struct PageFetcher {
    client: reqwest::blocking::Client,
}

impl PageFetcher {
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        let certs = config.ssl_context()?;
        if config.allow_insecure {
            print_insecure_warning()?;
        }
        let mut builder = reqwest::blocking::Client::builder()
            .user_agent(concat!("tldr-rust-client/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(TIMEOUT);
        if !certs.is_empty() {
            builder = builder.tls_built_in_root_certs(false);
            for cert in certs {
                builder = builder.add_root_certificate(cert);
            }
        }
        if config.allow_insecure {
            builder = builder
                .danger_accept_invalid_certs(true)
                .danger_accept_invalid_hostnames(true);
        }
        let client = builder.build().context("failed to build HTTP client")?;
        Ok(PageFetcher { client })
    }

    pub fn fetch_page(
        &self,
        command: &str,
        platform: &str,
        language: &str,
        source: &str,
    ) -> anyhow::Result<Option<Vec<u8>>> {
        let url = build_page_url(source, platform, command, language);
        let response = self
            .client
            .get(&url)
            .timeout(TIMEOUT)
            .send()
            .with_context(|| format!("network error fetching {url}"))?;
        match response.status() {
            StatusCode::NOT_FOUND => Ok(None),
            status if status.is_success() => {
                let body = response
                    .bytes()
                    .with_context(|| format!("network error reading {url}"))?;
                Ok(Some(body.to_vec()))
            }
            status => bail!("unexpected HTTP status {status} fetching {url}"),
        }
    }
}
