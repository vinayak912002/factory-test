use std::process;

use tldr::cli;

fn real_main() -> anyhow::Result<()> {
    ctrlc::set_handler(|| {
        println!("\nExited on keyboard interrupt.");
        process::exit(0);
    })?;
    cli::run()
}

fn main() {
    if let Err(err) = real_main() {
        eprintln!("error: {err}");
        for cause in err.chain().skip(1) {
            eprintln!("caused by: {cause}");
        }
        process::exit(1);
    }
}
