use std::fs;
use std::path::Path;
use std::sync::Mutex;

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

fn path_str(path: &Path) -> &str {
    path.to_str().expect("utf-8 temp path")
}

fn user_cache_at(home: &Path) -> LocalCache {
    std::env::set_var("XDG_CACHE_HOME", path_str(home));
    LocalCache::new(&Config::from_env())
}

// @AC-033:unit (BR-06): with TLDR_CACHE_MAX_AGE=0 a freshly stored page is not fresh.
#[test]
fn test_ac_033__unit__is_fresh_false_when_max_age_zero() {
    let home = TempDir::new().expect("temp dir");
    with_env(&[], || {
        let cache = user_cache_at(home.path());
        cache.store_page(b"# ls\n\n> Fresh.\n", "ls", "linux", "en");
        assert!(
            cache.is_fresh("ls", "linux", "en", 168),
            "BR-06: a page stored just now is fresh within the default 168 hours"
        );
        assert!(
            !cache.is_fresh("ls", "linux", "en", 0),
            "AC-033: with max age 0 every cached page is stale"
        );
    });
}

// @AC-034:unit (BR-06): with TLDR_CACHE_ENABLED=0 the cache neither reads nor writes page files.
#[test]
fn test_ac_034__unit__disabled_cache_neither_reads_nor_writes() {
    let home = TempDir::new().expect("temp dir");
    with_env(&[], || {
        let enabled = user_cache_at(home.path());
        enabled.store_page(b"# ls\n\n> OLD.\n", "ls", "linux", "en");

        std::env::set_var("TLDR_CACHE_ENABLED", "0");
        let disabled = user_cache_at(home.path());
        assert!(
            disabled.load_page("ls", "linux", "en").is_none(),
            "AC-034: a disabled cache must not read a stored page"
        );
        disabled.store_page(b"# ls\n\n> NEW.\n", "ls", "linux", "en");
        std::env::remove_var("TLDR_CACHE_ENABLED");

        let reopened = user_cache_at(home.path());
        assert_eq!(
            reopened.load_page("ls", "linux", "en").as_deref(),
            Some(&b"# ls\n\n> OLD.\n"[..]),
            "AC-034: a disabled cache must not overwrite the stored page"
        );
    });
}

// @AC-048:unit (BR-07): a system-cache page is always fresh, even with max age 0.
#[test]
fn test_ac_048__unit__system_cache_is_fresh_even_with_zero_max_age() {
    let base = TempDir::new().expect("temp dir");
    let share = base.path().join("share");
    with_env(&[("XDG_DATA_DIRS", path_str(&share))], || {
        user_cache_at(&share).store_page(b"# ls\n\n> SYSTEM.\n", "ls", "linux", "en");
        let system = LocalCache::system_cache()
            .expect("BR-07: the tldr directory under XDG_DATA_DIRS is the system cache");
        assert!(
            system.is_fresh("ls", "linux", "en", 0),
            "AC-048: system cache entries are served without a freshness check"
        );
    });
}

// @AC-051:unit (BR-32): an empty cached page file is treated as missing.
#[test]
fn test_ac_051__unit__empty_page_is_missing() {
    let home = TempDir::new().expect("temp dir");
    with_env(&[], || {
        let cache = user_cache_at(home.path());
        let path = cache
            .page_path("ls", "linux", "en")
            .expect("a user cache path");
        fs::create_dir_all(path.parent().expect("page has a parent dir")).expect("make page dir");

        fs::write(&path, b"").expect("write empty page");
        assert!(
            cache.load_page("ls", "linux", "en").is_none(),
            "AC-051: an empty page file is treated as missing"
        );

        fs::write(&path, b"# ls\n").expect("write valid page");
        assert!(
            cache.load_page("ls", "linux", "en").is_some(),
            "AC-051: control - a non-empty valid page is loaded"
        );
    });
}

// @AC-051:unit (BR-32): a cached page file that is not valid UTF-8 is treated as missing.
#[test]
fn test_ac_051__unit__non_utf8_page_is_missing() {
    let home = TempDir::new().expect("temp dir");
    with_env(&[], || {
        let cache = user_cache_at(home.path());
        let path = cache
            .page_path("ls", "linux", "en")
            .expect("a user cache path");
        fs::create_dir_all(path.parent().expect("page has a parent dir")).expect("make page dir");

        fs::write(&path, [0xff, 0xfe, b'#', 0x80]).expect("write non-utf8 page");
        assert!(
            cache.load_page("ls", "linux", "en").is_none(),
            "AC-051: a page file that is not valid UTF-8 is treated as missing"
        );

        fs::write(&path, b"# ls\n").expect("write valid page");
        assert!(
            cache.load_page("ls", "linux", "en").is_some(),
            "AC-051: control - a valid UTF-8 page is loaded"
        );
    });
}

// @AC-055:unit (BR-36): storing into an unwritable cache returns normally and writes nothing.
// The cache root is a regular file, so no page directory can be created under it, whoever runs the test.
#[test]
fn test_ac_055__unit__store_into_unwritable_cache_returns_and_writes_nothing() {
    let home = TempDir::new().expect("temp dir");
    let root = home.path().join("tldr");
    fs::write(&root, b"not a directory").expect("make cache root a regular file");

    with_env(&[], || {
        let cache = user_cache_at(home.path());
        cache.store_page(b"# ls\n\n> Not stored.\n", "ls", "linux", "en");
        assert!(
            cache.load_page("ls", "linux", "en").is_none(),
            "BR-36: a page that could not be stored is not in the cache"
        );
        assert!(
            !cache
                .page_path("ls", "linux", "en")
                .expect("a user cache path")
                .exists(),
            "BR-36: no page file is written into an unwritable cache"
        );
    });
}

// @AC-056:unit (BR-07): the system cache skips empty and relative XDG_DATA_DIRS entries.
#[test]
fn test_ac_056__unit__system_cache_skips_empty_and_relative_entries() {
    let base = TempDir::new().expect("temp dir");
    let cwd = base.path().join("cwd");
    let share = base.path().join("share");
    let without_tldr = base.path().join("plain");
    fs::create_dir_all(&without_tldr).expect("make dir without tldr");

    let original_cwd = std::env::current_dir().expect("current dir");
    with_env(&[], || {
        user_cache_at(&cwd).store_page(b"# ls\n\n> FROM CWD.\n", "ls", "linux", "en");
        user_cache_at(&share).store_page(b"# ls\n\n> FROM SHARE.\n", "ls", "linux", "en");

        std::env::set_current_dir(&cwd).expect("enter cwd");
        let entries = format!(":.:{}:{}", without_tldr.display(), share.display());
        std::env::set_var("XDG_DATA_DIRS", &entries);
        let system = LocalCache::system_cache();
        let page = system
            .as_ref()
            .and_then(|cache| cache.load_page("ls", "linux", "en"));
        std::env::set_current_dir(&original_cwd).expect("restore cwd");

        let page = page.expect("AC-056: the first absolute entry with a tldr directory is used");
        assert_eq!(
            String::from_utf8_lossy(&page),
            "# ls\n\n> FROM SHARE.\n",
            "AC-056: the empty and relative entries are not the system cache"
        );
    });
}
