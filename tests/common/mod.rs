#![allow(dead_code)]

use std::path::Path;
use std::process::Command as StdCommand;

use mockito::{Mock, ServerGuard};

pub const PLATFORMS: [&str; 9] = [
    "android", "freebsd", "linux", "netbsd", "openbsd", "osx", "sunos", "windows", "common",
];

pub const GIT_COMMIT_BODY: &str = "# git commit\n\n> Record changes to the repository.\n> More information: <https://git-scm.com/docs/git-commit>.\n\n- Commit staged changes with a message:\n\n`git commit -m \"{{message}}\"`\n";

pub const LS_BODY: &str =
    "# ls\n\n> List directory contents.\n\n- List files one per line:\n\n`ls -1`\n";

/// Pins the environment of a `tldr` process: an isolated cache directory,
/// platform `linux`, language `en`, a C locale, and the given page source.
pub fn isolate(cmd: &mut StdCommand, cache: &Path, source: &str) {
    cmd.env("XDG_CACHE_HOME", cache)
        .env("TLDR_PLATFORM", "linux")
        .env("TLDR_LANGUAGE", "en")
        .env("TLDR_PAGES_SOURCE_LOCATION", source)
        .env("LANG", "C")
        .env_remove("TLDR_DOWNLOAD_CACHE_LOCATION");
}

/// Answers `GET /<platform>/<page>.md` with 404 on every platform, including `common`.
/// The returned mocks must stay alive until the test has finished.
pub fn not_found_everywhere(server: &mut ServerGuard, page: &str) -> Vec<Mock> {
    PLATFORMS
        .iter()
        .map(|platform| {
            server
                .mock("GET", format!("/{platform}/{page}.md").as_str())
                .with_status(404)
                .create()
        })
        .collect()
}
