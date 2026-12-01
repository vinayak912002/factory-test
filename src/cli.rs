use std::collections::BTreeSet;
use std::io::{self, IsTerminal, Write};

use anyhow::Context;
use clap::builder::PossibleValuesParser;
use clap::{ArgAction, CommandFactory, Parser};

use crate::cache::LocalCache;
use crate::config::Config;
use crate::fetch::{build_bundle_url, extract_bundle, PageFetcher};
use crate::language::resolve_languages;
use crate::platform::{platform_list, VALID_PLATFORMS};
use crate::render::{render_page, ColorScheme, DisplayMode};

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
    let colors = ColorScheme::from_env();
    let mode = display_mode(&args);
    if args.update {
        let config = Config::from_env();
        let languages = resolve_languages(args.language.as_deref());
        update_cache(&config, &languages)?;
        if args.command.is_empty()
            && args.render.is_none()
            && !args.clear_cache
            && !args.list
            && args.search.is_none()
        {
            return Ok(());
        }
    }
    if args.clear_cache {
        let config = Config::from_env();
        let languages = resolve_languages(args.language.as_deref());
        return LocalCache::new(&config).clear(&languages);
    }
    if args.list {
        return print_command_list(&args);
    }
    if let Some(path) = &args.render {
        return render_file(path, &args, mode, &colors);
    }
    if let Some(keyword) = &args.search {
        return search_commands(&args, keyword);
    }
    if !args.command.is_empty() {
        return lookup(&args, mode, &colors);
    }
    Ok(())
}

fn update_cache(config: &Config, languages: &[String]) -> anyhow::Result<()> {
    if !config.network_enabled {
        eprintln!(
            "`--update` needs network access and is not possible with network access disabled (TLDR_NETWORK_ENABLED=0)."
        );
        std::process::exit(1);
    }
    let fetcher = PageFetcher::new(config)?;
    let cache = LocalCache::new(config);
    if !cache.has_dir() {
        eprintln!(
            "warning: no user cache directory (set XDG_CACHE_HOME or HOME); `--update` stores nothing"
        );
    }
    for language in languages {
        let url = build_bundle_url(&config.download_cache, language);
        match fetcher.download_bundle(language, &url)? {
            Some(bytes) => cache.store_bundle(&extract_bundle(&bytes)?, language),
            None => eprintln!("warning: no bundle for language `{language}`"),
        }
    }
    Ok(())
}

fn display_mode(args: &Args) -> DisplayMode {
    let from_env = match std::env::var("TLDR_OPTIONS").as_deref() {
        Ok("short") => DisplayMode::Short,
        Ok("both") => DisplayMode::Both,
        _ => DisplayMode::Long,
    };
    match (args.short_options, args.long_options) {
        (true, false) => DisplayMode::Short,
        (false, true) => DisplayMode::Long,
        (true, true) => DisplayMode::Both,
        (false, false) => from_env,
    }
}

fn render_file(
    path: &str,
    args: &Args,
    mode: DisplayMode,
    colors: &ColorScheme,
) -> anyhow::Result<()> {
    let page = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            eprintln!("{path}: no such file");
            std::process::exit(1);
        }
        Err(error) => return Err(error.into()),
    };
    output(&page, args, mode, colors)?;
    Ok(())
}

fn output(page: &[u8], args: &Args, mode: DisplayMode, colors: &ColorScheme) -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    if args.markdown {
        render_page(page, mode, colors, true, &mut out)
    } else if args.color || stdout.is_terminal() {
        render_page(page, mode, colors, false, &mut out)
    } else {
        let mut rendered = Vec::new();
        render_page(page, mode, colors, false, &mut rendered)?;
        out.write_all(&strip_ansi(&rendered))
    }
}

fn strip_ansi(bytes: &[u8]) -> Vec<u8> {
    let mut stripped = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && bytes.get(i + 1) == Some(&b'[') {
            if let Some(offset) = bytes[i + 2..].iter().position(u8::is_ascii_alphabetic) {
                i += 2 + offset + 1;
                continue;
            }
        }
        stripped.push(bytes[i]);
        i += 1;
    }
    stripped
}

fn lookup(args: &Args, mode: DisplayMode, colors: &ColorScheme) -> anyhow::Result<()> {
    let command = args.command.join("-").to_lowercase();
    let config = Config::from_env();
    let fetcher = PageFetcher::new(&config)?;
    let source = args.source.as_deref().unwrap_or(&config.pages_source);
    let platforms = platform_list(args.platform.as_deref());
    let languages = resolve_languages(args.language.as_deref());
    let user_cache = config.use_cache.then(|| LocalCache::new(&config));
    let system_cache = config.use_cache.then(LocalCache::system_cache).flatten();
    let mut hits = collect_hits(&platforms, &languages, |platform, language| {
        Ok(find_cached(
            system_cache.as_ref(),
            user_cache.as_ref(),
            &config,
            &command,
            (platform, language),
        ))
    })?;
    if hits.is_empty() && config.network_enabled {
        hits = collect_hits(&platforms, &languages, |platform, language| {
            fetch_network(
                user_cache.as_ref(),
                &fetcher,
                source,
                &command,
                (platform, language),
            )
        })?;
    }
    let Some((shown, bytes)) = hits.first() else {
        if config.network_enabled {
            eprintln!("`{command}` documentation is not available.");
            eprintln!(
                "If you want to contribute it, feel free to send a pull request to: {CONTRIBUTE_URL}"
            );
        } else {
            eprintln!(
                "`{command}` is not cached and network access is disabled (TLDR_NETWORK_ENABLED=0)."
            );
        }
        std::process::exit(1);
    };
    output(bytes, args, mode, colors)?;
    if args.platform.is_none() && shown != &platforms[0] && shown != "common" {
        eprintln!("warning: `{command}` page comes from the `{shown}` platform");
    }
    print_other_platforms(&command, &hits[1..]);
    Ok(())
}

fn print_command_list(args: &Args) -> anyhow::Result<()> {
    for name in cached_command_names(args) {
        println!("{name}");
    }
    Ok(())
}

fn cached_command_names(args: &Args) -> BTreeSet<String> {
    let config = Config::from_env();
    let platforms = platform_list(args.platform.as_deref());
    let languages = resolve_languages(args.language.as_deref());
    let scope = if args.platform.is_some() {
        &platforms[..1]
    } else {
        &platforms[..]
    };
    let user_cache = config.use_cache.then(|| LocalCache::new(&config));
    let system_cache = config.use_cache.then(LocalCache::system_cache).flatten();
    let mut names = BTreeSet::new();
    for cache in [user_cache, system_cache].into_iter().flatten() {
        names.extend(cache.list_commands(scope, &languages));
    }
    names
}

fn search_commands(args: &Args, keyword: &str) -> anyhow::Result<()> {
    let names = cached_command_names(args);
    if names.is_empty() {
        println!("The cache is empty. Run `tldr --update` to download pages.");
        return Ok(());
    }
    let needle = keyword.to_lowercase();
    let matches: Vec<&String> = names
        .iter()
        .filter(|name| name.to_lowercase().contains(&needle))
        .collect();
    if matches.is_empty() {
        eprintln!("No cached commands match `{keyword}`.");
        std::process::exit(1);
    }
    for name in matches {
        println!("{name}");
    }
    Ok(())
}

fn collect_hits(
    platforms: &[String],
    languages: &[String],
    mut find: impl FnMut(&str, &str) -> anyhow::Result<Option<Vec<u8>>>,
) -> anyhow::Result<Vec<(String, Vec<u8>)>> {
    let mut hits = Vec::new();
    for platform in platforms {
        for language in languages {
            if let Some(bytes) = find(platform, language)? {
                hits.push((platform.clone(), bytes));
                break;
            }
        }
    }
    Ok(hits)
}

fn find_cached(
    system_cache: Option<&LocalCache>,
    user_cache: Option<&LocalCache>,
    config: &Config,
    command: &str,
    (platform, language): (&str, &str),
) -> Option<Vec<u8>> {
    if let Some(page) = system_cache.and_then(|cache| cache.load_page(command, platform, language))
    {
        return Some(page);
    }
    let cache = user_cache?;
    if cache.is_fresh(command, platform, language, config.max_cache_age) {
        return cache.load_page(command, platform, language);
    }
    None
}

fn fetch_network(
    user_cache: Option<&LocalCache>,
    fetcher: &PageFetcher,
    source: &str,
    command: &str,
    (platform, language): (&str, &str),
) -> anyhow::Result<Option<Vec<u8>>> {
    let fetched = fetcher
        .fetch_page(command, platform, language, source)
        .with_context(|| format!("could not fetch `{command}`"))?;
    if let (Some(bytes), Some(cache)) = (&fetched, user_cache) {
        cache.store_page(bytes, command, platform, language);
    }
    Ok(fetched)
}

fn print_other_platforms(command: &str, others: &[(String, Vec<u8>)]) {
    if others.is_empty() {
        return;
    }
    let names: Vec<&str> = others
        .iter()
        .map(|(platform, _)| platform.as_str())
        .collect();
    eprintln!(
        "note: `{command}` is also available for {} other platforms: {}",
        others.len(),
        names.join(", ")
    );
}
