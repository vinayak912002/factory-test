use clap::{ArgAction, Parser};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const CLIENT_SPEC_VERSION: &str = "2.3";

#[derive(Parser)]
#[command(name = "tldr", disable_version_flag = true)]
pub struct Args {
    /// Print version information and exit
    #[arg(short = 'v', long = "version", action = ArgAction::SetTrue)]
    pub version: bool,
}

pub fn run() -> anyhow::Result<()> {
    let args = Args::parse();
    if args.version {
        println!("tldr {VERSION} (Client Specification {CLIENT_SPEC_VERSION})");
    }
    Ok(())
}
