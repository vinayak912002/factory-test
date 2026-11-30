use std::io::Write;

use anyhow::Context;
use clap::builder::PossibleValuesParser;
use clap::{ArgAction, CommandFactory, Parser};

use crate::config::Config;
use crate::fetch::PageFetcher;
use crate::platform::{detect_platform, VALID_PLATFORMS};

const CONTRIBUTE_URL: &str = "https://github.com/tldr-pages/tldr";

#[derive(Parser, Debug)]
#[command(
    version = "1.0.0 (Client Specification 2.3)",
    disable_version_flag = true
)]
pub struct Args {
    #[arg(short = 'v', long = "version", action = ArgAction::Version)]
    pub version: (),

    #[arg(long = "search")]
    pub search: Option<String>,

    #[arg(short = 'u', long = "update")]
    pub update: bool,

    #[arg(short = 'k', long = "clear-cache")]
    pub clear_cache: bool,

    #[arg(short = 'p', long = "platform", value_parser = PossibleValuesParser::new(VALID_PLATFORMS))]
    pub platform: Option<String>,

    #[arg(short = 'l', long = "list")]
    pub list: bool,

    #[arg(short = 's', long = "source")]
    pub source: Option<String>,

    #[arg(short = 'c', long = "color")]
    pub color: bool,

    #[arg(short = 'r', long = "render")]
    pub render: Option<String>,

    #[arg(short = 'L', long = "language")]
    pub language: Option<String>,

    #[arg(short = 'm', long = "markdown")]
    pub markdown: bool,

    #[arg(long = "short-options")]
    pub short_options: bool,

    #[arg(long = "long-options")]
    pub long_options: bool,

    #[arg(long = "print-completion")]
    pub print_completion: bool,

    pub command: Vec<String>,
}

pub fn run() -> anyhow::Result<()> {
    if std::env::args().len() == 1 {
        eprint!("{}", Args::command().render_help());
        std::process::exit(1);
    }

    let args = Args::parse();
    if args.print_completion {
        println!("--print-completion is not supported by this client.");
        std::process::exit(0);
    }
    if !args.command.is_empty() {
        return lookup(&args);
    }
    Ok(())
}

fn lookup(args: &Args) -> anyhow::Result<()> {
    let command = args.command.join("-").to_lowercase();
    let config = Config::from_env();
    let fetcher = PageFetcher::new(&config)?;
    let source = args.source.as_deref().unwrap_or(&config.pages_source);
    for platform in [detect_platform(), "common"] {
        let page = fetcher
            .fetch_page(&command, platform, "en", source)
            .with_context(|| format!("could not fetch `{command}`"))?;
        if let Some(bytes) = page {
            std::io::stdout().write_all(&bytes)?;
            return Ok(());
        }
    }
    eprintln!("`{command}` documentation is not available.");
    eprintln!(
        "If you want to contribute it, feel free to send a pull request to: {CONTRIBUTE_URL}"
    );
    std::process::exit(1);
}
