// Kept in its own test binary: the tests mutate process-wide environment variables.

use std::fs;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use tempfile::TempDir;
use tldr::cache::LocalCache;
use tldr::config::Config;

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Resolves a `LocalCache` rooted at a fresh temporary `XDG_CACHE_HOME`. The caller must hold
/// `ENV_LOCK`.
fn cache_in(root: &TempDir) -> LocalCache {
    std::env::set_var("XDG_CACHE_HOME", root.path());
    std::env::set_var("TLDR_CACHE_MAX_AGE", "168");
    std::env::set_var("TLDR_CACHE_ENABLED", "1");
    LocalCache::new(&Config::from_env())
}

/// @AC-007:unit — BR-06: a page modified 0 hours ago is within the 168-hour maximum age, so
/// `is_fresh` returns true.
#[test]
fn ac_007__unit__page_modified_now_is_fresh_within_max_age() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let root = TempDir::new().expect("temp cache root");
    let cache = cache_in(&root);
    cache.store_page(b"# ls\n", "ls", "linux", "en");

    assert!(cache.is_fresh("ls", "linux", "en", 168));
}

/// @AC-007:unit — BR-06: a page modified 169 hours ago is older than the 168-hour maximum age,
/// so `is_fresh` returns false.
#[test]
fn ac_007__unit__page_modified_169_hours_ago_is_stale_beyond_max_age() {
    let _guard = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let root = TempDir::new().expect("temp cache root");
    let cache = cache_in(&root);
    cache.store_page(b"# ls\n", "ls", "linux", "en");
    let page = cache.page_path("ls", "linux", "en");
    let old = SystemTime::now() - Duration::from_secs(169 * 3600);
    fs::File::options()
        .write(true)
        .open(&page)
        .expect("open cached page")
        .set_modified(old)
        .expect("age cached page");

    assert!(!cache.is_fresh("ls", "linux", "en", 168));
}
