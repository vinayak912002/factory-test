# tldr

A Rust client for [tldr pages](https://github.com/tldr-pages/tldr).

## Usage

```text
tldr [OPTIONS] [COMMAND]...
```

Running `tldr` with no arguments prints the help to stderr and exits with status 1.

`tldr --version` prints `tldr 1.0.0 (Client Specification 2.3)` and exits 0.

### Platform

`-p`/`--platform` selects the page directory. Valid values:

- `android`
- `common`
- `freebsd`
- `linux`
- `netbsd`
- `openbsd`
- `osx`
- `sunos`
- `windows`

An unrecognised platform is an argument error: `tldr --platform invalid_plat` exits with status 2.

### Shell completion

`--print-completion` is accepted but not supported. It prints a not-supported notice and exits 0.

## Testing

### Build and run

```sh
cargo build --release
./target/release/tldr --version      # tldr 1.0.0 (Client Specification 2.3)
./target/release/tldr tar            # fetches and renders the real page
./target/release/tldr --update       # downloads the page archive into the cache
./target/release/tldr --search git   # cached command names containing "git"
./target/release/tldr --list | head
./target/release/tldr -p osx ls
```

Give each try its own cache by setting `HOME` (and `XDG_CACHE_HOME`) to a temporary folder.

### Test suite

```sh
cargo test --all-targets
```

The tests are in `tests/`. They run offline: network behaviour is tested against a local stand-in server. Test names carry the acceptance criterion they check (for example `test_ac_012__...`), and each test is tagged `@AC-xxx` in a comment.

At release 1 (`30ebb01`), 110 tests passed with no network access, on Linux with Rust 1.90.0.

### In a container (from Windows)

The binary is built and tested for Linux. From Windows, run it in a Linux container that has Rust installed. Mount the repository at `/app`, then run the commands above inside it, for example:

```sh
docker run --rm -it -v "<path-to-repo>:/app" -w /app -e HOME=/tmp/h rust:1.90 bash
```

### Release verification

Before release 1, the build was deployed to staging and checked by 12 independent end-to-end scenarios, which all passed. The evidence pack is in `evidence/<run-id>/`, and the release decision in `docs/decisions/`.
