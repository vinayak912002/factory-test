use std::io::Write;
use std::time::Duration;

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

use crate::config::Config;

const TIMEOUT: Duration = Duration::from_secs(10);
const INSECURE_WARNING: &str =
    "warning: TLDR_ALLOW_INSECURE=1 is set; TLS certificate and hostname checks are disabled";

fn print_insecure_warning() -> std::io::Result<()> {
    let mut stderr = StandardStream::stderr(ColorChoice::Always);
    stderr.set_color(ColorSpec::new().set_fg(Some(Color::Yellow)))?;
    writeln!(stderr, "{INSECURE_WARNING}")?;
    stderr.reset()?;
    stderr.flush()
}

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
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        let mut builder = reqwest::blocking::Client::builder()
            .user_agent(concat!("tldr-rust-client/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(TIMEOUT);
        if let Some(path) = &config.cert_path {
            let bytes = std::fs::read(path)?;
            builder = builder.tls_built_in_root_certs(false);
            for certificate in reqwest::Certificate::from_pem_bundle(&bytes)? {
                builder = builder.add_root_certificate(certificate);
            }
        }
        if config.allow_insecure {
            print_insecure_warning()?;
            builder = builder
                .danger_accept_invalid_certs(true)
                .danger_accept_invalid_hostnames(true);
        }
        let client = builder.build()?;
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
