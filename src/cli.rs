use std::env;
use std::io::{self, Write};
use std::process;

use clap::builder::PossibleValuesParser;
use clap::{ArgAction, CommandFactory, Parser};

use crate::config::Config;
use crate::fetch::PageFetcher;
use crate::platform::{detect_platform, VALID_PLATFORMS};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const CLIENT_SPEC_VERSION: &str = "2.3";
const CONTRIBUTE_URL: &str = "https://github.com/tldr-pages/tldr";

#[derive(Parser)]
#[command(name = "tldr", disable_version_flag = true)]
pub struct Args {
    /// Print version information and exit
    #[arg(short = 'v', long = "version", action = ArgAction::SetTrue)]
    pub version: bool,

    /// Update the local cache of pages
    #[arg(short = 'u', long = "update", action = ArgAction::SetTrue)]
    pub update: bool,

    /// Clear the local cache
    #[arg(short = 'k', long = "clear-cache", action = ArgAction::SetTrue)]
    pub clear_cache: bool,

    /// Override the platform (one of the valid platform names)
    #[arg(
        short = 'p',
        long = "platform",
        value_name = "PLATFORM",
        value_parser = PossibleValuesParser::new(VALID_PLATFORMS)
    )]
    pub platform: Option<String>,

    /// List all pages for the current platform
    #[arg(short = 'l', long = "list", action = ArgAction::SetTrue)]
    pub list: bool,

    /// Search pages for a keyword
    #[arg(long = "search", value_name = "KEYWORD")]
    pub search: Option<String>,

    /// Use the given source
    #[arg(short = 's', long = "source", value_name = "SOURCE")]
    pub source: Option<String>,

    /// Colorize the output
    #[arg(short = 'c', long = "color", action = ArgAction::SetTrue)]
    pub color: bool,

    /// Render a local page file
    #[arg(short = 'r', long = "render", value_name = "FILE")]
    pub render: Option<String>,

    /// Use the given language
    #[arg(short = 'L', long = "language", value_name = "LANG")]
    pub language: Option<String>,

    /// Output the page as markdown
    #[arg(short = 'm', long = "markdown", action = ArgAction::SetTrue)]
    pub markdown: bool,

    /// List the short options
    #[arg(long = "short-options", action = ArgAction::SetTrue)]
    pub short_options: bool,

    /// List the long options
    #[arg(long = "long-options", action = ArgAction::SetTrue)]
    pub long_options: bool,

    /// Print shell completion (not supported)
    #[arg(long = "print-completion", action = ArgAction::SetTrue)]
    pub print_completion: bool,

    /// Command name(s) to look up
    pub command: Vec<String>,
}

pub fn run() -> anyhow::Result<()> {
    if env::args_os().len() == 1 {
        eprint!("{}", Args::command().render_help());
        process::exit(1);
    }
    let args = Args::parse();
    if args.version {
        println!("tldr {VERSION} (Client Specification {CLIENT_SPEC_VERSION})");
    }
    if args.print_completion {
        println!("--print-completion is not supported");
    }
    if !args.command.is_empty() {
        lookup_page(&args)?;
    }
    Ok(())
}

fn lookup_page(args: &Args) -> anyhow::Result<()> {
    let command = args.command.join("-").to_lowercase();
    let config = Config::from_env();
    let source = args.source.as_deref().unwrap_or(&config.pages_source);
    let fetcher = PageFetcher::new(&config)?;
    for platform in [detect_platform(), "common"] {
        match fetcher.fetch_page(&command, platform, "en", source) {
            Ok(Some(bytes)) => {
                io::stdout().write_all(&bytes)?;
                return Ok(());
            }
            Ok(None) => continue,
            Err(err) => {
                eprintln!("error: failed to fetch the page '{command}': {err:#}");
                process::exit(1);
            }
        }
    }
    eprintln!(
        "error: the '{command}' page is not available on any platform. \
         Contribute it at {CONTRIBUTE_URL}"
    );
    process::exit(1);
}
