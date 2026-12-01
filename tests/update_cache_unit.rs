#![allow(non_snake_case)]

use std::fs::File;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use tempfile::TempDir;
use tldr::cache::LocalCache;
use tldr::config::Config;

const CACHE_ENV: [&str; 4] = [
    "XDG_CACHE_HOME",
    "XDG_DATA_DIRS",
    "TLDR_CACHE_ENABLED",
    "TLDR_CACHE_MAX_AGE",
];

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn with_env<T>(set: &[(&str, &str)], body: impl FnOnce() -> T) -> T {
    let _guard = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for name in CACHE_ENV {
        std::env::remove_var(name);
    }
    for (name, value) in set {
        std::env::set_var(name, value);
    }
    let result = body();
    for name in CACHE_ENV {
        std::env::remove_var(name);
    }
    result
}

fn user_cache_at(home: &Path) -> LocalCache {
    std::env::set_var("XDG_CACHE_HOME", home.to_str().expect("utf-8 temp path"));
    LocalCache::new(&Config::from_env())
}

// @AC-007:unit (BR-06, BR-05): a page stored just now is fresh under the default 168-hour limit,
// as a page that `tldr --update` has just written is after AC-007.
#[test]
fn test_ac_007__unit__page_stored_now_is_fresh() {
    let home = TempDir::new().expect("temp dir");
    with_env(&[], || {
        let cache = user_cache_at(home.path());
        cache.store_page(b"# ls\n\n> Fresh.\n", "ls", "linux", "en");
        assert!(
            cache.is_fresh("ls", "linux", "en", 168),
            "BR-06: a page modified 0 hours ago is fresh with max age 168"
        );
    });
}

// @AC-007:unit (BR-06): a page modified 169 hours ago is stale when the max age is 168 hours.
#[test]
fn test_ac_007__unit__page_modified_169_hours_ago_is_stale() {
    let home = TempDir::new().expect("temp dir");
    with_env(&[], || {
        let cache = user_cache_at(home.path());
        cache.store_page(b"# ls\n\n> Old.\n", "ls", "linux", "en");
        let page = cache
            .page_path("ls", "linux", "en")
            .expect("a user cache path");
        let modified = SystemTime::now() - Duration::from_secs(169 * 3600);
        File::options()
            .write(true)
            .open(&page)
            .expect("open stored page")
            .set_modified(modified)
            .expect("set page modification time");
        assert!(
            !cache.is_fresh("ls", "linux", "en", 168),
            "BR-06: a page modified 169 hours ago is stale with max age 168"
        );
    });
}
