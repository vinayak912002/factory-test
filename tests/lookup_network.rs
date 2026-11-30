use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use tempfile::TempDir;

const STALL_DEADLINE: Duration = Duration::from_secs(60);

fn spawn_tldr(cache: &TempDir, source: &str, args: &[&str]) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_tldr"))
        .args(args)
        .env("XDG_CACHE_HOME", cache.path())
        .env("XDG_DATA_DIRS", cache.path())
        .env("TLDR_PAGES_SOURCE_LOCATION", source)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("tldr process starts")
}

fn stalled_source() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local listener");
    let source = format!("http://{}", listener.local_addr().expect("local addr"));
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
            Err(error) => panic!("tldr never connected: {error}"),
        }
    }
}

// @AC-038 (BR-25, BR-29): a request that takes longer than 10 seconds exits 1 with a network-error message.
#[test]
fn test_ac_038__request_over_ten_seconds_exits_one_with_error_message() {
    let cache = TempDir::new().expect("temp dir");
    let (_listener, source) = stalled_source();
    let started = Instant::now();

    let mut child = spawn_tldr(&cache, &source, &["ls"]);
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll tldr") {
            break status;
        }
        if started.elapsed() > STALL_DEADLINE {
            child.kill().expect("kill stalled tldr");
            panic!("tldr did not exit within {STALL_DEADLINE:?} of a stalled request");
        }
        thread::sleep(Duration::from_millis(50));
    };
    let output = child.wait_with_output().expect("collect tldr output");

    assert_eq!(status.code(), Some(1));
    assert!(
        !output.stderr.is_empty(),
        "a network-error message is printed to stderr"
    );
    assert!(
        started.elapsed() >= Duration::from_secs(10),
        "the request is allowed to run for the full 10-second timeout"
    );
}

// @AC-044 (BR-02): SIGINT during a page lookup prints a cancellation notice to stdout and exits 0.
#[cfg(unix)]
#[test]
fn test_ac_044__sigint_during_lookup_prints_notice_and_exits_zero() {
    let cache = TempDir::new().expect("temp dir");
    let (listener, source) = stalled_source();

    let child = spawn_tldr(&cache, &source, &["ls"]);
    let pid = child.id();
    let _request = accept_within(&listener, Duration::from_secs(20));

    let sent = Command::new("kill")
        .args(["-INT", &pid.to_string()])
        .status()
        .expect("send SIGINT");
    assert!(sent.success(), "SIGINT is delivered to the tldr process");

    let output = child.wait_with_output().expect("collect tldr output");

    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("Exited on keyboard interrupt."),
        "stdout holds the cancellation notice, got: {stdout:?}"
    );
}
