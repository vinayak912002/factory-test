# tldr

A command-line client for [tldr pages](https://tldr.sh).

## Usage

```text
tldr [OPTIONS] [COMMAND]...
```

### Options

| Flag | Description |
| --- | --- |
| `-v`, `--version` | Print version information and exit. |
| `-u`, `--update` | Update the local cache of pages. |
| `-k`, `--clear-cache` | Clear the local cache. |
| `-p`, `--platform <PLATFORM>` | Override the platform. See valid values below. |
| `-l`, `--list` | List all pages for the current platform. |
| `--search <KEYWORD>` | Search pages for a keyword. |
| `-s`, `--source <SOURCE>` | Use the given source. |
| `-c`, `--color` | Colorize the output. |
| `-r`, `--render <FILE>` | Render a local page file. |
| `-L`, `--language <LANG>` | Use the given language. |
| `-m`, `--markdown` | Output the page as markdown. |
| `--short-options` | List the short options. |
| `--long-options` | List the long options. |
| `--print-completion` | Not supported; prints a notice and exits 0. |

### Positional arguments

`COMMAND` is zero or more command names to look up, for example `tldr tar`.

### Valid `--platform` values

`android`, `common`, `freebsd`, `linux`, `netbsd`, `openbsd`, `osx`, `sunos`, `windows`.

### Exit codes

| Situation | Exit code |
| --- | --- |
| No arguments: help is printed to stderr. | 1 |
| Invalid `--platform` value: argument parsing error. | 2 |
| `--print-completion`: a not-supported notice is printed to stdout. | 0 |
