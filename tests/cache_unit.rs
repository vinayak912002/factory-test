// Kept in its own test binary: the tests mutate process-wide environment variables.

use std::fs;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use tempfile::TempDir;
use tldr::cache::LocalCache;
use tldr::config::Config;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn config(max_cache_age: u64) -> Config {
    Config {
        use_cache: true,
        max_cache_age,
        pages_source: "https://example.invalid/pages".to_string(),
        download_cache: "https://example.invalid/tldr.zip".to_string(),
        allow_insecure: false,
        cert_path: None,
        network_enabled: true,
    }
}

/// @AC-033:unit — BR-06: with TLDR_CACHE_MAX_AGE=0 every cached page is stale, including a page
/// stored a moment ago, so `is_fresh` returns false with a max age of 0.
#[test]
fn ac_033__unit__zero_max_age_treats_every_cached_page_as_stale() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let root = TempDir::new().expect("temp cache root");
    std::env::set_var("XDG_CACHE_HOME", root.path());

    let cache = LocalCache::new(&config(0));
    cache.store_page(b"# ls\n", "ls", "linux", "en");
    assert!(
        cache.page_path("ls", "linux", "en").exists(),
        "store_page must write the page before freshness is checked"
    );

    assert!(!cache.is_fresh("ls", "linux", "en", 0));
}

/// @AC-048:unit — BR-07: system-cache pages are served without a freshness check, so
/// `is_fresh` is true for a system-cache page even when it is far older than any max age,
/// including a max age of 0.
#[test]
fn ac_048__unit__system_cache_page_is_fresh_regardless_of_age() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let data = TempDir::new().expect("temp data dir");
    fs::create_dir_all(data.path().join("tldr")).expect("system cache dir");
    std::env::set_var("XDG_DATA_DIRS", data.path());

    let system = LocalCache::system_cache().expect("system cache found under XDG_DATA_DIRS");
    let page = system.page_path("ls", "linux", "en");
    fs::create_dir_all(page.parent().expect("page has a parent")).expect("platform dir");
    fs::write(&page, b"# ls\n").expect("write system page");
    let long_ago = SystemTime::now() - Duration::from_secs(1000 * 3600);
    fs::File::options()
        .write(true)
        .open(&page)
        .expect("open system page")
        .set_modified(long_ago)
        .expect("age system page");

    assert!(system.is_fresh("ls", "linux", "en", 0));
}

/// @AC-034:unit — BR-06: with TLDR_CACHE_ENABLED=0 (`use_cache` false) `LocalCache` neither
/// reads nor writes a cache file: `store_page` writes no file, and `load_page` returns None even
/// when a page file already exists at its path.
#[test]
fn ac_034__unit__disabled_cache_neither_reads_nor_writes() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let root = TempDir::new().expect("temp cache root");
    std::env::set_var("XDG_CACHE_HOME", root.path());

    let disabled = Config {
        use_cache: false,
        ..config(168)
    };
    let cache = LocalCache::new(&disabled);

    cache.store_page(b"# ls\n", "ls", "linux", "en");
    assert!(
        !cache.page_path("ls", "linux", "en").exists(),
        "store_page must not write a file when the cache is disabled"
    );

    let page = cache.page_path("ls", "linux", "en");
    fs::create_dir_all(page.parent().expect("page has a parent")).expect("platform dir");
    fs::write(&page, b"# ls\n").expect("write page");
    assert!(
        cache.load_page("ls", "linux", "en").is_none(),
        "load_page must return None when the cache is disabled"
    );
}
