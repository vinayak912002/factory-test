use std::env;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::process;

use anyhow::Context;
use clap::builder::PossibleValuesParser;
use clap::{ArgAction, CommandFactory, Parser};

use crate::cache::LocalCache;
use crate::config::Config;
use crate::fetch::{extract_bundle, PageFetcher};
use crate::language::resolve_languages;
use crate::platform::{platform_list, VALID_PLATFORMS};
use crate::render::{render_page, ColorScheme, DisplayMode};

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
    if args.update {
        let config = Config::from_env();
        if !config.network_enabled {
            eprintln!(
                "error: no bundle could be fetched because network access is disabled by TLDR_NETWORK_ENABLED=0"
            );
            process::exit(1);
        }
        let languages = resolve_languages(args.language.as_deref());
        let fetcher = PageFetcher::new(&config)?;
        let cache = LocalCache::new(&config);
        for language in &languages {
            let bytes = fetcher.download_bundle(language, &config.download_cache)?;
            let pages = extract_bundle(&bytes)?;
            cache.store_bundle(language, &pages);
        }
    }
    if args.clear_cache {
        let config = Config::from_env();
        let languages = resolve_languages(args.language.as_deref());
        LocalCache::new(&config).clear(&languages)?;
        return Ok(());
    }
    if args.list {
        let config = Config::from_env();
        let languages = resolve_languages(args.language.as_deref());
        let order = platform_list(args.platform.as_deref());
        for name in LocalCache::new(&config).list_commands(&order[..1], &languages) {
            println!("{name}");
        }
        return Ok(());
    }
    let colors = ColorScheme::from_env();
    let mode = display_mode(&args);
    if let Some(path) = &args.render {
        render_local(path, &args, mode, &colors)?;
    } else if let Some(keyword) = &args.search {
        search_commands(keyword, &args)?;
    } else if !args.command.is_empty() {
        lookup_page(&args, mode, &colors)?;
    }
    Ok(())
}

fn search_commands(keyword: &str, args: &Args) -> anyhow::Result<()> {
    let config = Config::from_env();
    let cache = LocalCache::new(&config);
    let languages = resolve_languages(args.language.as_deref());
    let all_platforms: Vec<String> = VALID_PLATFORMS.iter().map(|p| p.to_string()).collect();
    if cache.list_commands(&all_platforms, &languages).is_empty() {
        println!("the local cache is empty; run 'tldr --update' to download pages");
        return Ok(());
    }
    let order = platform_list(args.platform.as_deref());
    let needle = keyword.to_lowercase();
    let matches: Vec<String> = cache
        .list_commands(&order, &languages)
        .into_iter()
        .filter(|name| name.to_lowercase().contains(&needle))
        .collect();
    if matches.is_empty() {
        eprintln!("error: no cached command matches '{keyword}'");
        process::exit(1);
    }
    for name in matches {
        println!("{name}");
    }
    Ok(())
}

fn display_mode(args: &Args) -> DisplayMode {
    let env_mode = match env::var("TLDR_OPTIONS").as_deref() {
        Ok("short") => DisplayMode::Short,
        Ok("both") => DisplayMode::Both,
        _ => DisplayMode::Long,
    };
    match (args.short_options, args.long_options) {
        (true, true) => DisplayMode::Both,
        (true, false) => DisplayMode::Short,
        (false, true) => DisplayMode::Long,
        (false, false) => env_mode,
    }
}

fn strip_sgr(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && bytes.get(i + 1) == Some(&b'[') {
            let mut end = i + 2;
            while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b';') {
                end += 1;
            }
            if bytes.get(end) == Some(&b'm') {
                i = end + 1;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

fn write_page(page: &[u8], args: &Args, mode: DisplayMode, colors: &ColorScheme) -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    if args.markdown {
        render_page(&mut out, page, mode, colors, true)
    } else if args.color || io::stdout().is_terminal() {
        render_page(&mut out, page, mode, colors, false)
    } else {
        let mut buf = Vec::new();
        render_page(&mut buf, page, mode, colors, false)?;
        out.write_all(&strip_sgr(&buf))
    }
}

fn render_local(
    path: &str,
    args: &Args,
    mode: DisplayMode,
    colors: &ColorScheme,
) -> anyhow::Result<()> {
    let page = match fs::read(path) {
        Ok(page) => page,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            eprintln!("error: no such file: '{path}'");
            process::exit(1);
        }
        Err(err) => return Err(err).with_context(|| format!("failed to read '{path}'")),
    };
    write_page(&page, args, mode, colors)?;
    Ok(())
}

struct Sources {
    system: Option<LocalCache>,
    user: LocalCache,
    fetcher: Option<PageFetcher>,
    max_age_hours: u64,
}

fn lookup_page(args: &Args, mode: DisplayMode, colors: &ColorScheme) -> anyhow::Result<()> {
    let command = args.command.join("-").to_lowercase();
    let config = Config::from_env();
    let source = args.source.as_deref().unwrap_or(&config.pages_source);
    let sources = Sources {
        system: LocalCache::system_cache(),
        user: LocalCache::new(&config),
        fetcher: config
            .network_enabled
            .then(|| PageFetcher::new(&config))
            .transpose()?,
        max_age_hours: config.max_cache_age,
    };
    let order = platform_list(args.platform.as_deref());
    let languages = resolve_languages(args.language.as_deref());
    let (hits, first_error) = collect_hits(&sources, &command, source, &order, &languages);
    let Some((_, first_page)) = hits.first() else {
        if let Some(err) = first_error {
            eprintln!("error: failed to fetch the page '{command}': {err:#}");
            process::exit(1);
        }
        if !config.network_enabled {
            eprintln!(
                "error: the '{command}' page is not in the local cache and network access is disabled by TLDR_NETWORK_ENABLED=0"
            );
            process::exit(1);
        }
        eprintln!(
            "error: the '{command}' page is not available on any platform. \
             Contribute it at {CONTRIBUTE_URL}"
        );
        process::exit(1);
    };
    write_page(first_page, args, mode, colors)?;
    print_platform_notes(args, &order, &hits);
    Ok(())
}

fn find_page(
    sources: &Sources,
    command: &str,
    platform: &str,
    language: &str,
    source: &str,
) -> anyhow::Result<Option<Vec<u8>>> {
    if let Some(page) = sources
        .system
        .as_ref()
        .and_then(|system| system.load_page(command, platform, language))
    {
        return Ok(Some(page));
    }
    if sources
        .user
        .is_fresh(command, platform, language, sources.max_age_hours)
    {
        if let Some(page) = sources.user.load_page(command, platform, language) {
            return Ok(Some(page));
        }
    }
    let Some(fetcher) = &sources.fetcher else {
        return Ok(None);
    };
    let fetched = fetcher.fetch_page(command, platform, language, source)?;
    if let Some(page) = &fetched {
        sources.user.store_page(page, command, platform, language);
    }
    Ok(fetched)
}

fn collect_hits(
    sources: &Sources,
    command: &str,
    source: &str,
    order: &[String],
    languages: &[String],
) -> (Vec<(String, Vec<u8>)>, Option<anyhow::Error>) {
    let mut hits = Vec::new();
    let mut first_error = None;
    for platform in order {
        for language in languages {
            match find_page(sources, command, platform, language, source) {
                Ok(Some(bytes)) => {
                    hits.push((platform.clone(), bytes));
                    break;
                }
                Ok(None) => {}
                Err(err) => {
                    eprintln!("warning: skipping platform '{platform}', failed to fetch the page '{command}': {err:#}");
                    first_error.get_or_insert(err);
                }
            }
        }
    }
    (hits, first_error)
}

fn print_platform_notes(args: &Args, order: &[String], hits: &[(String, Vec<u8>)]) {
    let (found_on, _) = &hits[0];
    let current = &order[0];
    if args.platform.is_none() && found_on != current && found_on != "common" {
        eprintln!("warning: the page was found for platform '{found_on}', not the current platform '{current}'");
    }
    if hits.len() > 1 {
        let others: Vec<&str> = hits[1..]
            .iter()
            .map(|(platform, _)| platform.as_str())
            .collect();
        eprintln!(
            "note: the page is also available for {} other platform(s): {}",
            others.len(),
            others.join(", ")
        );
    }
}
