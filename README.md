# jump-rs

English | [简体中文](README.zh-CN.md)

[![CI](https://github.com/WowYouCanReallyDance/jump-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/WowYouCanReallyDance/jump-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/jump-rs.svg)](https://crates.io/crates/jump-rs)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Jump to a local directory using a mnemonic tag — automatic `cd` through shell integration.

`jump-rs` marks directories with short tags and lets you jump to them with a single command.
It is a small, daemon-less CLI written in Rust: one static binary, no database, no background process.

## Features

- **Tag-based jumping** — mark a directory with a tag, then `jump-rs <tag>` (or the shorter `jp <tag>`) changes your shell's current directory.
- **One tag, many directories** — a tag can point to multiple paths. Jumps rotate through them in heat-descending order, so every path gets visited. Select a specific one with `tag#N` (e.g. `work#0`, `work#1`; numbering starts at 0).
- **Heat-ordered fuzzy completion** — press Tab after typing a tag prefix to see candidates ordered by heat; matching is case-insensitive subsequence matching. Dynamic completion works in bash, zsh, fish and PowerShell (`sh` / `ksh` / `csh` get the wrapper functions only).
- **Table listing** — `jump-rs --list` prints tag → path → heat as a table.
- **Zero infrastructure** — data lives in a single JSON file (`~/.jump-rs/store.json`); optional config in `~/.jump-rs/jump-rs.toml`.
- **Localized** — CLI messages follow `LC_ALL` / `LC_MESSAGES` / `LANG` and ship with 35 locales (English fallback).
- **Cross-platform** — prebuilt binaries for macOS, Linux and Windows on amd64 and arm64.

## Installation

### Prebuilt binaries (GitHub Releases)

Download the archive for your platform from the [Releases](https://github.com/WowYouCanReallyDance/jump-rs/releases) page, verify it with `SHA256SUMS`, extract `jump-rs` (or `jump-rs.exe`) and put it on your `PATH`.

| Archive (`jump-rs-v<version>-<os-arch>.<ext>`) | Target | Notes |
|---|---|---|
| `macos-arm64.tar.gz` | `aarch64-apple-darwin` | native |
| `macos-amd64.tar.gz` | `x86_64-apple-darwin` | native |
| `linux-amd64.tar.gz` | `x86_64-unknown-linux-musl` | static musl |
| `linux-arm64.tar.gz` | `aarch64-unknown-linux-musl` | static musl |
| `windows-amd64.zip` | `x86_64-pc-windows-msvc` | static CRT (`+crt-static`) |
| `windows-arm64.zip` | `aarch64-pc-windows-msvc` | static CRT (`+crt-static`) |

Each archive contains only the `jump-rs` binary. `jp` is not shipped — it is a shell function created by `jump-rs init`.

### Cargo

```sh
cargo install jump-rs --locked
# or, with cargo-binstall:
cargo binstall jump-rs
```

### Package managers

```sh
# Homebrew (macOS / Linux)
brew tap WowYouCanReallyDance/jump-rs
brew install jump-rs

# Scoop (Windows)
scoop bucket add jump-rs https://github.com/WowYouCanReallyDance/scoop-jump-rs
scoop install jump-rs

# winget (Windows)
winget install --id WowYouCanReallyDance.JumpRs --exact

# AUR (Arch Linux)
yay -S jump-rs-bin

# APT (Debian / Ubuntu)
sudo install -d /etc/apt/keyrings
curl -fsSL https://wowyoucanreallydance.github.io/jump-rs/apt/jump-rs.asc -o /etc/apt/keyrings/jump-rs.asc
echo "deb [signed-by=/etc/apt/keyrings/jump-rs.asc] https://wowyoucanreallydance.github.io/jump-rs/apt stable main" | sudo tee /etc/apt/sources.list.d/jump-rs.list
sudo apt-get update && sudo apt-get install jump-rs

# DNF (RHEL / Fedora)
sudo curl -fsSL https://wowyoucanreallydance.github.io/jump-rs/rpm/jump-rs.repo -o /etc/yum.repos.d/jump-rs.repo
sudo dnf install jump-rs
```

A MacPorts binary `Portfile` is also published to the project's `gh-pages` ports tree (`ports/sysutils/jump-rs/Portfile`).

### Docker

```sh
docker run --rm ghcr.io/wowyoucanreallydance/jump-rs --help
# keep data on a volume:
docker run --rm -e JUMP_HOME=/data -v jump-rs-data:/data ghcr.io/wowyoucanreallydance/jump-rs -m work /data
```

The image is built `FROM scratch` with the static musl binary as its entrypoint.

## Shell setup

A standalone binary cannot change its parent shell's working directory, so `jump-rs` ships a small wrapper (`jump-rs` function + `jp` alias/function). Load the integration once in your shell rc file:

| Shell | Add to your rc file |
|---|---|
| bash / zsh | `eval "$(jump-rs init bash)"` / `eval "$(jump-rs init zsh)"` |
| sh / ksh | `eval "$(jump-rs init sh)"` / `eval "$(jump-rs init ksh)"` |
| fish | `jump-rs init fish \| source` |
| csh / tcsh | ``eval "`jump-rs init csh`"`` |
| PowerShell | `Invoke-Expression (jump-rs init powershell \| Out-String)` |

`jump-rs init <shell>` outputs both the wrapper and the completion script (dynamic tag completion for bash / zsh / fish / PowerShell). `jump-rs completion <shell>` prints the completion script only (`bash`, `zsh`, `fish`, `powershell`, `elvish`).

## Usage

```sh
# mark a directory (path may be absolute, relative, or a subdirectory of the cwd)
jump-rs -m work ~/Projects/work

# jump (requires shell integration loaded)
jump-rs work
jp work

# a tag can point to several directories — jumps rotate by heat
jump-rs -m work ~/Projects/work-archive
jump-rs work        # visits one path per jump, heat +1 each time

# pick a specific path (heat-descending index, starting at 0)
jump-rs work#0
jump-rs work#1

# list all tags (table: TAG / PATH / HEAT)
jump-rs --list

# print the resolved path without jumping (useful in scripts)
cd "$(jump-rs --print work)"
```

Notes:

- A tag must not be empty, must not start with `-`, and must not contain `#` (`#` is reserved for the `tag#N` selector).
- Marking the same `tag` + `path` again is idempotent.
- Paths are normalized before saving; existing paths are canonicalized (symlinks resolved).
- Every jump increments the target path's heat and remembers the last jumped path; the next jump continues with the next path in heat-descending order.
- Completion (`__complete`) returns candidates ordered by heat; the typed prefix is matched as a case-insensitive subsequence. In zsh the candidate list is column-aligned and short/long options are paired.
- The `jump-rs --print <tag>` flag is intended for shell integration; without it, `jump-rs <tag>` only prints a hint telling you how to enable shell integration.

## Configuration & data

| Path | Purpose |
|---|---|
| `~/.jump-rs/store.json` | Tag → path store: `{"tags": {"<tag>": [{"path": "...", "heat": 0}]}, "last": {"<tag>": "<path>"}}` |
| `~/.jump-rs/jump-rs.toml` | Optional config (`store_file`, default `store.json`) |
| `JUMP_HOME` env var | Overrides the data directory (default `~/.jump-rs`) |

## Build from source

Requires Rust 1.85+ (edition 2024); the exact toolchain is pinned in `rust-toolchain.toml`.

```sh
cargo build --locked                 # dev profile (debug info, not stripped)
cargo build --locked --profile prod  # release profile (LTO, single codegen unit, stripped)
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --all -- --check
```

Project layout: `src/` (CLI, commands, store, config, i18n, shell init), `locales/` (35 locale JSON files), `tests/` (CLI integration tests), `scripts/` (release validation, smoke/e2e tests, packaging and publishing helpers), `.github/workflows/` (`ci.yml` for PR/push checks, `release.yml` for tag-triggered releases).

## Release channels & versioning

- Versioning is SemVer. Pre-release tags are `vX.Y.Z-dev`, `vX.Y.Z-alpha`, `vX.Y.Z-beta`, `vX.Y.Z-rc` (no numeric suffix); stable tags are `vX.Y.Z`.
- Pre-release tags (pushed on `dev`) only publish GitHub Release assets (the 6 platform archives + `SHA256SUMS`).
- Stable tags (pushed on the `dev → main` merge commit) additionally build and test package bodies (`.deb`, `.rpm`, Arch, Homebrew, Scoop, winget, Docker, MacPorts) and publish them to the package registries.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.
