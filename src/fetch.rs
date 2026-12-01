use std::io::{Cursor, Read, Write};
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

pub fn build_bundle_url(base: &str, language: &str) -> String {
    let stem = match base.strip_suffix(".zip") {
        Some(stem) => stem.to_string(),
        None => base.trim_end_matches('/').to_string(),
    };
    format!("{stem}-pages.{language}.zip")
}

fn is_safe_entry_name(name: &str) -> bool {
    !name.starts_with('/') && !name.contains('\\') && !name.split('/').any(|part| part == "..")
}

fn split_page_entry(name: &str) -> Option<(&str, &str)> {
    let stem = name.strip_suffix(".md")?;
    let (platform, command) = stem.rsplit_once('/')?;
    (!platform.is_empty() && !command.is_empty()).then_some((platform, command))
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

    pub fn download_bundle(
        &self,
        _language: &str,
        download_url: &str,
    ) -> anyhow::Result<Option<Vec<u8>>> {
        let response = self.client.get(download_url).timeout(TIMEOUT).send()?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let bytes = response.error_for_status()?.bytes()?;
        Ok(Some(bytes.to_vec()))
    }
}

pub fn extract_bundle(zip_bytes: &[u8]) -> anyhow::Result<Vec<(String, String, Vec<u8>)>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes))?;
    let mut pages = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        if !is_safe_entry_name(&name) {
            continue;
        }
        let Some((platform, command)) = split_page_entry(&name) else {
            continue;
        };
        let (platform, command) = (platform.to_string(), command.to_string());
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        pages.push((platform, command, bytes));
    }
    Ok(pages)
}
