fn main() {
    let handler = ctrlc::set_handler(|| {
        println!();
        println!("Exited on keyboard interrupt.");
        std::process::exit(0);
    });
    if let Err(error) = handler {
        eprintln!("{error}");
        std::process::exit(1);
    }
    if let Err(error) = tldr::cli::run() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}
