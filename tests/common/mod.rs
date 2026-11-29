#![allow(dead_code)]

use std::io::{Cursor, Write};
use std::path::Path;

pub mod ansi;

use assert_cmd::Command;
use mockito::{Mock, ServerGuard};

pub const PLATFORMS: [&str; 9] = [
    "android", "freebsd", "linux", "netbsd", "openbsd", "osx", "sunos", "windows", "common",
];

pub const GIT_COMMIT_BODY: &str = "# git commit\n\n> Record changes to the repository.\n> More information: <https://git-scm.com/docs/git-commit>.\n\n- Commit staged changes with a message:\n\n`git commit -m \"{{message}}\"`\n";

pub const LS_BODY: &str =
    "# ls\n\n> List directory contents.\n\n- List files one per line:\n\n`ls -1`\n";

/// The environment of a `tldr` process: an isolated cache directory,
/// platform `linux`, language `en`, a C locale, and the given page source.
pub fn isolation_env(cache: &Path, source: &str) -> Vec<(&'static str, String)> {
    vec![
        ("XDG_CACHE_HOME", cache.display().to_string()),
        ("TLDR_PLATFORM", "linux".to_string()),
        ("TLDR_LANGUAGE", "en".to_string()),
        ("TLDR_PAGES_SOURCE_LOCATION", source.to_string()),
        ("LANG", "C".to_string()),
    ]
}

/// Pins the environment of a `tldr` process built by `assert_cmd`.
pub fn isolate(cmd: &mut Command, cache: &Path, source: &str) {
    cmd.envs(isolation_env(cache, source))
        .env_remove("TLDR_DOWNLOAD_CACHE_LOCATION");
}

/// A zip bundle holding one entry per `(path, body)` pair, as served for `--update`.
pub fn bundle_zip(entries: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (path, body) in entries {
        zip.start_file(*path, zip::write::SimpleFileOptions::default())
            .expect("start zip entry");
        zip.write_all(body.as_bytes()).expect("write zip entry");
    }
    zip.finish().expect("finish zip").into_inner()
}

/// The base URL of a local port that nothing listens on.
pub fn unreachable_url() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind free port");
    let port = listener.local_addr().expect("local addr").port();
    drop(listener);
    format!("http://127.0.0.1:{port}")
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

/// Serves `page` on every platform: 200 with a page describing itself as `description` for each
/// platform named in `pages`, and 404 everywhere else, `common` included unless it is named.
/// The returned mocks must stay alive until the test has finished.
pub fn serve_pages(server: &mut ServerGuard, page: &str, pages: &[(&str, &str)]) -> Vec<Mock> {
    PLATFORMS
        .iter()
        .map(|platform| {
            let mock = server.mock("GET", format!("/{platform}/{page}.md").as_str());
            match pages.iter().find(|(name, _)| name == platform) {
                Some((_, description)) => mock
                    .with_status(200)
                    .with_body(format!(
                        "# {page}\n\n> {description}\n\n- Example:\n\n`{page} -1`\n"
                    ))
                    .create(),
                None => mock.with_status(404).create(),
            }
        })
        .collect()
}
