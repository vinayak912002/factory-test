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
