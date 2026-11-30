use clap::{ArgAction, Parser};

#[derive(Parser, Debug)]
#[command(
    version = "1.0.0 (Client Specification 2.3)",
    disable_version_flag = true
)]
pub struct Args {
    #[arg(short = 'v', long = "version", action = ArgAction::Version)]
    version: (),
}

pub fn run() -> anyhow::Result<()> {
    let _args = Args::parse();
    Ok(())
}
