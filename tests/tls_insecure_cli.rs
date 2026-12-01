use std::fs::{self, File};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use mockito::{Matcher, Server};
use tempfile::TempDir;

const LS_PAGE: &str = "# ls\n\n> List directory contents.\n\n- List all files:\n\n`ls -a`\n";
const YELLOW: &str = "\x1b[33m";
const ACCEPT_DEADLINE: Duration = Duration::from_secs(20);

struct KillOnDrop(Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn stalled_https_source() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local listener");
    let source = format!("https://{}", listener.local_addr().expect("local addr"));
    (listener, source)
}

fn accept_within(listener: &TcpListener, deadline: Duration) -> TcpStream {
    listener
        .set_nonblocking(true)
        .expect("nonblocking listener");
    let start = Instant::now();
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).expect("blocking stream");
                return stream;
            }
            Err(_) if start.elapsed() < deadline => thread::sleep(Duration::from_millis(20)),
            Err(error) => panic!("tldr never sent a request: {error}"),
        }
    }
}

// @AC-039 (BR-28): with `TLDR_ALLOW_INSECURE=1`, the yellow warning is printed before the first request is sent.
#[test]
fn test_ac_039__insecure_warning_is_yellow_and_printed_before_first_request() {
    let cache = TempDir::new().expect("temp dir");
    let output = TempDir::new().expect("temp dir for output");
    let stdout_path = output.path().join("stdout.txt");
    let stderr_path = output.path().join("stderr.txt");
    let (listener, source) = stalled_https_source();

    let _child = KillOnDrop(
        Command::new(env!("CARGO_BIN_EXE_tldr"))
            .args(["-c", "ls"])
            .env("XDG_CACHE_HOME", cache.path())
            .env("XDG_DATA_DIRS", cache.path())
            .env("TLDR_PAGES_SOURCE_LOCATION", &source)
            .env("TLDR_ALLOW_INSECURE", "1")
            .env("TLDR_LANGUAGE", "en")
            .stdin(Stdio::null())
            .stdout(File::create(&stdout_path).expect("stdout file"))
            .stderr(File::create(&stderr_path).expect("stderr file"))
            .spawn()
            .expect("tldr process starts"),
    );

    let _request = accept_within(&listener, ACCEPT_DEADLINE);
    let stderr_before_request = fs::read_to_string(&stderr_path).expect("read stderr");

    assert!(
        stderr_before_request.contains(YELLOW),
        "a yellow warning is printed on stderr before the first insecure request, got: {stderr_before_request:?}"
    );
}

// @AC-039 (BR-28): `TLDR_ALLOW_INSECURE=1 tldr ls` connects to the source, renders the page, exits 0, and warns in yellow.
#[test]
fn test_ac_039__insecure_mode_connects_renders_page_and_exits_zero() {
    let cache = TempDir::new().expect("temp dir");
    let mut server = Server::new();
    let page = server
        .mock("GET", Matcher::Regex(r"^/[^/]+/ls\.md$".to_string()))
        .with_status(200)
        .with_body(LS_PAGE)
        .expect_at_least(1)
        .create();

    let output = Command::new(env!("CARGO_BIN_EXE_tldr"))
        .args(["-c", "ls"])
        .env("XDG_CACHE_HOME", cache.path())
        .env("XDG_DATA_DIRS", cache.path())
        .env("TLDR_PAGES_SOURCE_LOCATION", server.url())
        .env("TLDR_ALLOW_INSECURE", "1")
        .env("TLDR_LANGUAGE", "en")
        .stdin(Stdio::null())
        .output()
        .expect("tldr runs");

    assert_eq!(output.status.code(), Some(0));
    page.assert();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("directory contents"),
        "the page is rendered on stdout, got: {stdout:?}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(YELLOW),
        "the insecure-mode warning is yellow on stderr, got: {stderr:?}"
    );
}
