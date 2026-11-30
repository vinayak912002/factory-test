use clap::builder::PossibleValuesParser;
use clap::{ArgAction, CommandFactory, Parser};

use crate::platform::VALID_PLATFORMS;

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
    pub source: bool,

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
    Ok(())
}
