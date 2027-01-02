# jump-rs

[English](README.md) | 简体中文

[![CI](https://github.com/WowYouCanReallyDance/jump-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/WowYouCanReallyDance/jump-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/jump-rs.svg)](https://crates.io/crates/jump-rs)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#许可证)

用助记词 tag 快速跳转到本地目录——通过 shell 集成实现自动 `cd`。

`jump-rs` 用简短的 tag 标记目录，一条命令即可跳转过去。
它是一个用 Rust 编写的小型 CLI：无 daemon、无数据库，单个静态二进制即可运行。

## 功能特性

- **按 tag 跳转** —— 用 tag 标记目录后，`jump-rs <tag>`（或更短的 `jp <tag>`）即可切换当前 shell 的工作目录。
- **一对多 tag** —— 一个 tag 可以对应多个目录；每次跳转按热度降序轮换，保证每个路径都能被访问到。用 `tag#N`（如 `work#0`、`work#1`，编号从 0 起）可精确跳转到指定路径。
- **热度排序的模糊补全** —— 输入 tag 前缀后按 Tab 可看到按热度排序的候选列表，匹配方式为大小写不敏感的子序列模糊匹配。bash、zsh、fish、PowerShell 支持动态补全（`sh` / `ksh` / `csh` 仅提供包装函数）。
- **表格列表** —— `jump-rs --list` 以表格形式显示 tag → path → heat。
- **零额外依赖** —— 数据保存在单个 JSON 文件（`~/.jump-rs/store.json`）中，可选配置为 `~/.jump-rs/jump-rs.toml`。
- **多语言** —— CLI 提示跟随 `LC_ALL` / `LC_MESSAGES` / `LANG`，内置 35 种语言（缺省回退英文）。
- **跨平台** —— 提供 macOS、Linux、Windows 的 amd64 / arm64 预编译二进制。

## 安装

### 预编译二进制（GitHub Releases）

从 [Releases](https://github.com/WowYouCanReallyDance/jump-rs/releases) 页面下载对应平台的归档，用 `SHA256SUMS` 校验后解压出 `jump-rs`（Windows 为 `jump-rs.exe`），放到 `PATH` 中即可。

| 归档（`jump-rs-v<version>-<os-arch>.<ext>`） | 构建目标 | 说明 |
|---|---|---|
| `macos-arm64.tar.gz` | `aarch64-apple-darwin` | 原生构建 |
| `macos-amd64.tar.gz` | `x86_64-apple-darwin` | 原生构建 |
| `linux-amd64.tar.gz` | `x86_64-unknown-linux-musl` | 静态链接 musl |
| `linux-arm64.tar.gz` | `aarch64-unknown-linux-musl` | 静态链接 musl |
| `windows-amd64.zip` | `x86_64-pc-windows-msvc` | 静态链接 CRT（`+crt-static`） |
| `windows-arm64.zip` | `aarch64-pc-windows-msvc` | 静态链接 CRT（`+crt-static`） |

每个归档内只含 `jump-rs` 可执行文件；`jp` 不随包分发，它是 `jump-rs init` 生成的 shell function。

### Cargo

```sh
cargo install jump-rs --locked
# 或使用 cargo-binstall：
cargo binstall jump-rs
```

### 包管理器

```sh
# Homebrew（macOS / Linux）
brew tap WowYouCanReallyDance/jump-rs
brew install jump-rs

# Scoop（Windows）
scoop bucket add jump-rs https://github.com/WowYouCanReallyDance/scoop-jump-rs
scoop install jump-rs

# winget（Windows）
winget install --id WowYouCanReallyDance.JumpRs --exact

# AUR（Arch Linux）
yay -S jump-rs-bin

# APT（Debian / Ubuntu）
sudo install -d /etc/apt/keyrings
curl -fsSL https://wowyoucanreallydance.github.io/jump-rs/apt/jump-rs.asc -o /etc/apt/keyrings/jump-rs.asc
echo "deb [signed-by=/etc/apt/keyrings/jump-rs.asc] https://wowyoucanreallydance.github.io/jump-rs/apt stable main" | sudo tee /etc/apt/sources.list.d/jump-rs.list
sudo apt-get update && sudo apt-get install jump-rs

# DNF（RHEL / Fedora）
sudo curl -fsSL https://wowyoucanreallydance.github.io/jump-rs/rpm/jump-rs.repo -o /etc/yum.repos.d/jump-rs.repo
sudo dnf install jump-rs
```

MacPorts 的 binary `Portfile` 也会发布到项目 `gh-pages` 的 ports tree（`ports/sysutils/jump-rs/Portfile`）。

### Docker

```sh
docker run --rm ghcr.io/wowyoucanreallydance/jump-rs --help
# 用卷保存数据：
docker run --rm -e JUMP_HOME=/data -v jump-rs-data:/data ghcr.io/wowyoucanreallydance/jump-rs -m work /data
```

镜像基于 `FROM scratch`，入口为静态 musl 二进制。

## Shell 集成

独立二进制无法改变父 shell 的工作目录，因此 `jump-rs` 提供了一层包装函数（`jump-rs` 函数 + `jp` 别名/函数）。在 shell 的 rc 文件中加载一次即可：

| Shell | 在 rc 文件中加入 |
|---|---|
| bash / zsh | `eval "$(jump-rs init bash)"` / `eval "$(jump-rs init zsh)"` |
| sh / ksh | `eval "$(jump-rs init sh)"` / `eval "$(jump-rs init ksh)"` |
| fish | `jump-rs init fish \| source` |
| csh / tcsh | ``eval "`jump-rs init csh`"`` |
| PowerShell | `Invoke-Expression (jump-rs init powershell \| Out-String)` |

`jump-rs init <shell>` 同时输出包装函数与补全脚本（bash / zsh / fish / PowerShell 支持动态 tag 补全）；`jump-rs completion <shell>` 仅输出补全脚本（支持 `bash`、`zsh`、`fish`、`powershell`、`elvish`）。

## 使用方法

```sh
# 标记目录（路径可以是绝对路径、相对路径或当前目录下的子目录）
jump-rs -m work ~/Projects/work

# 跳转（需先加载 shell 集成）
jump-rs work
jp work

# 一个 tag 可以对应多个目录——每次跳转按热度轮换
jump-rs -m work ~/Projects/work-archive
jump-rs work        # 每次跳转访问一个路径，热度 +1

# 精确选择某个路径（按热度降序编号，从 0 起）
jump-rs work#0
jump-rs work#1

# 列出所有 tag（表格：TAG / PATH / HEAT）
jump-rs --list

# 只输出解析后的路径、不跳转（适合脚本中使用）
cd "$(jump-rs --print work)"
```

说明：

- tag 不能为空、不能以 `-` 开头、不能包含 `#`（`#` 保留给 `tag#N` 选择器）。
- 重复标记相同的 `tag` + `path` 是幂等的。
- 写入前会规范化路径；已存在的路径会 canonicalize（解析符号链接）。
- 每次跳转都会让目标路径热度 +1 并记录上次跳转的路径，下次跳转按热度降序继续轮换到下一个路径。
- 补全（`__complete`）按热度排序返回候选，输入前缀按大小写不敏感的子序列匹配；zsh 下候选按列对齐，长/短选项成对显示。
- `jump-rs --print <tag>` 供 shell 集成内部使用；不带 `--print` 直接执行 `jump-rs <tag>` 只会输出如何启用 shell 集成的提示。

## 配置与数据

| 路径 | 用途 |
|---|---|
| `~/.jump-rs/store.json` | tag → path 数据：`{"tags": {"<tag>": [{"path": "...", "heat": 0}]}, "last": {"<tag>": "<path>"}}` |
| `~/.jump-rs/jump-rs.toml` | 可选配置（`store_file`，默认 `store.json`） |
| `JUMP_HOME` 环境变量 | 覆盖数据目录（默认 `~/.jump-rs`） |

## 从源码构建

需要 Rust 1.85+（edition 2024），具体工具链版本固定在 `rust-toolchain.toml`。

```sh
cargo build --locked                 # dev profile（保留调试信息，不 strip）
cargo build --locked --profile prod  # 发布 profile（LTO、单 codegen unit、strip）
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --all -- --check
```

目录结构：`src/`（CLI、命令、存储、配置、i18n、shell init）、`locales/`（35 个语言 JSON）、`tests/`（CLI 集成测试）、`scripts/`（发布校验、冒烟/e2e 测试、打包与发布脚本）、`.github/workflows/`（`ci.yml` 用于 PR/push 检查，`release.yml` 用于 tag 触发的发布流程）。

## 发布通道与版本规则

- 版本号严格遵循 SemVer。预发布 tag 为 `vX.Y.Z-dev`、`vX.Y.Z-alpha`、`vX.Y.Z-beta`、`vX.Y.Z-rc`（后缀不带编号）；正式 tag 为 `vX.Y.Z`。
- 预发布 tag（打在 `dev` 分支上）仅发布 GitHub Release 资产（6 平台归档 + `SHA256SUMS`）。
- 正式 tag（打在 `dev → main` 的 merge commit 上）还会构建并测试各渠道包体（`.deb`、`.rpm`、Arch、Homebrew、Scoop、winget、Docker、MacPorts），并自动发布到各包管理器仓库。

## 许可证

本项目采用 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 双许可证，任选其一。
