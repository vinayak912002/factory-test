fn main() {
    if let Err(error) = tldr::cli::run() {
        eprintln!("{error:#}");
        std::process::exit(1);
    }
}
