### 当前项目是基于 rust edition = "2024" 的一个名为 jump-rs 的 cli-app 项目（主命令 `jump-rs`，短命令 `jp`），以下是它的要求和功能：
jump-rs 是一个可以方便地使用助记词 tag 跳转到本地目录的应用。下面我将详细描述 jump-rs 的功能和命令行方式：
1. cli support 基于 crate clap，async 采用 crate tokio；配置使用 clapfig 加载（`jump-rs.toml`，可用 `JUMP_HOME` 覆盖数据目录），tag-path 数据使用 serde_json 存储（`store.json`），无 daemon process；
2. jump-rs 支持 Windows、macOS 和 Linux 三大操作系统和 amd64、arm64 指令集架构，但是对 macOS 和 Linux 的支持级别是 tier1，所有一切功能和稳定性都以 tier1 支持为准，在跨平台场景下产生冲突时 tier1 优先保障；
3. 配置和数据存储的文件默认存储在用户家目录下的`.jump-rs`目录中（配置 `jump-rs.toml`、数据 `store.json`）；
4. 主命令是 `jump-rs`，命令简写/短命令为 `jp`；
5. 命令`jump-rs xxx`（`jp` 为其短命令）跳转到对应目录（纯二进制cli-app可能无法实现，需要外部shell配合实现cd，可参考当前项目中的代码及实现），其中`xxx`是助记词tag；可以根据键入的助记词 tag 按下 tab 键列出基于热度优先的列表并自动补全，补全列表内容支持根据未完成的助记词 tag 做子序列模糊搜索（大小写不敏感）；一对多 tag 的路径按热度降序编号为 `tag#0`、`tag#1`...（编号从 0 起），可用 `jump-rs tag#N` 精确跳转；
6. 命令`jump-rs --mark xxx path`(`--mark`同`-m`)用 tag 标记目录，其中`path`就是目录路径，可以是绝对路径、也可以是相对路径或当前目录下的某个目录（写入前规范化，已存在路径会 canonicalize）；助记词 tag 和目录优先一对一，可以一对多，一对多时基于热度优先策略轮换跳转到目标目录（每次跳转热度 +1 并记录上次跳转路径）；tag 不能为空、不能以 `-` 开头、不能包含 `#`；
7. 命令`jump-rs --list`(`--list`同`-l`)以表格显示 tag-path-heat 列表；
8. 命令`jump-rs --help`(`--help`同`-h`)显示帮助信息；
9. 支持shell补全提示，含参数值的动态补全：`jump-rs init <shell>` 输出 shell 集成脚本（`jump-rs`/`jp` 包装函数 + 补全，一次 `eval "$(jump-rs init zsh)"` 生效，支持 sh、bash、zsh、fish、ksh、csh、PowerShell），`jump-rs completion <shell>` 仅输出补全脚本（支持 clap_complete 的 bash、zsh、fish、PowerShell、elvish 等）；其中 sh/ksh/csh 仅提供包装函数（无 tab 补全），bash/zsh/fish/PowerShell 支持动态补全；zsh 补全列表按列对齐，长/短选项成对显示并可用 TAB 交替选择；动态候选项由内部隐藏命令 `jump-rs __complete` 查询；
10. rust代码采用最新的社区工程化最优风格，例如原代码中的`mod.rs`就不太好，是旧的写法，应该采用'file name is mod name'的风格；
11. 已按上述风格完成从 pjman 的清理与实现：源码采用 file name is mod name 风格（无 mod.rs），`Cargo.toml` 已移除数据库、日志等无关依赖，仅保留 clap、clap_complete、tokio、clapfig、serde/serde_json、thiserror、dirs、comfy-table、unicode-width 等必要依赖，并包含单元测试与 CLI 集成测试。

---

### CI/CD（GitHub Actions）与发布规约

**分支与 Tag 规则（严格执行）：**

| 来源分支 | Tag 形式 | 通道 | Release 类型 | 构建 profile | 构建产物及发布范围 |
|---|---|---|---|---|---|
| `dev` | `vX.Y.Z-dev` / `-alpha` / `-beta` / `-rc`（后缀**不编号**） | 预发布 | Prerelease（不标 Latest） | `dev` | 6 平台单二进制 → 全部测试通过 → **仅**发布 GitHub Release 资产（不进入任何包管理器仓库） |
| `main` | `vX.Y.Z`（如 `v0.1.0`） | 正式 | Latest | `prod` | 6 平台单二进制 → 全部测试 → GitHub Release（latest）→ 构建各渠道包体 → 全量 + 集成测试 → 包体附加到 GitHub Release 资产 → 自动上传各包管理器仓库 |

**版本号与晋级规则：**

- 通道顺序：`dev → alpha → beta → rc → stable`；版本号严格 SemVer（`MAJOR.MINOR.PATCH`），预发布 tag 为 `vX.Y.Z-<channel>`，**不带编号**（`v0.1.0-dev`，不是 `v0.1.0-dev.1`）。
- 每一轮的目标正式版号 X.Y.Z 由进入 `dev` 时确定，本轮所有通道共用同一 X.Y.Z：`v0.1.0-dev → v0.1.0-alpha → v0.1.0-beta → v0.1.0-rc → v0.1.0`。
- 同一通道再次发布（修 bug、重测、重新构建）不能复用 tag：**递增 Z**（`v0.1.0-dev → v0.1.1-dev`），本轮后续通道和最终正式版随之改为新的 Z（最终发 `v0.1.1`）。因此“首个正式版为 `v0.1.0`”仅在 `v0.1.0-dev` 一次晋级成功时成立，否则首个正式版为最后一次 `rc` 的 X.Y.Z。
- 只有明确声明破坏性变更才递增 X，新功能线才递增 Y，其余一律递增 Z。
- Tag 一旦推送即不可移动、不可删除重打；需要重发就递增 Z。预发布 tag 打在 `dev` 分支上，正式 tag 打在合入 `main` 后的 merge commit 上。
- `dev` 通道稳定后版本号冻结，进入 `alpha → beta → rc` 晋级；测试覆盖面与严格性逐层扩大（见下表）；`rc` 通过全量集成测试后合入 `main` 并打 `vX.Y.Z` 触发 stable 流程。
- SemVer 注意：`-dev` 在 SemVer 字典序里位于 `beta` 与 `rc` 之间（`alpha < beta < dev < rc`）。预发布只发 GitHub Release、不进任何仓库，所以当前不影响；**如果将来想把预发布发到 crates.io，必须改通道命名**（如 `nightly`/`canary` 或带编号的 `-alpha.1`）。

**分支保护与工作流约束：**

- 所有开发在 `dev` 及其衍生分支（`feat/*`、`fix/*`、`chore/*`、`docs/*`）进行，PR 合入 `dev`；`main` **只接受来自 `dev` 的 merge commit（`--no-ff`）**，禁止直接 commit / push。
- `dev` 保护：require PR + CI 通过 + 禁止 force push。
- `main` 保护：require PR（仅 `dev → main`）+ 检查通过 + 禁止 force push / 直推；**不要启用 “Require linear history”**（否则 merge commit 进不来）。
- Tag 保护：新建 ruleset 覆盖 `refs/tags/v*`，只有维护者或发布 workflow 可创建/删除/覆盖。
- Release workflow 入口校验：
  - `v*-dev|-alpha|-beta|-rc`：tag 必须位于 `dev` 历史中，且仅允许 `dev` 来源；
  - `vX.Y.Z`：tag 必须位于 `main` 上且是来自 `dev` 的合并；
  - 任何情况：tag 去掉 `v` 后必须与 `Cargo.toml` 的 `package.version` **完全一致**（含预发布后缀），不一致直接 fail；
  - 预发布 tag 不得触发任何“向包管理器上传”的 job。

**构建产物矩阵（6 目标）：**

| 产物名（os-arch） | Rust target | 构建 runner | 归档格式 | 说明 |
|---|---|---|---|---|
| `macos-arm64` | `aarch64-apple-darwin` | `macos-15`（arm64） | `.tar.gz` | 原生构建 |
| `macos-amd64` | `x86_64-apple-darwin` | `macos-15` 交叉编译（Intel runner 不可用时） | `.tar.gz` | 交叉产物需在测试阶段用 Rosetta 或冒烟用例验证 |
| `linux-amd64` | `x86_64-unknown-linux-musl` | `ubuntu-24.04` | `.tar.gz` | 静态链接 musl，单文件通用 |
| `linux-arm64` | `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm` | `.tar.gz` | 静态链接 musl |
| `windows-amd64` | `x86_64-pc-windows-msvc` | `windows-2025` | `.zip` | `+crt-static` 静态链接 CRT，不依赖 VC++ 运行库 |
| `windows-arm64` | `aarch64-pc-windows-msvc` | `windows-11-arm` | `.zip` | 原生构建 |

- 每个归档内只含**一个**可执行文件，文件名为 `jump-rs`（Windows 为 `jump-rs.exe`）；`jp` 仅是用户执行 `eval "$(jump-rs init <SHELL>)"` 后生成的 shell function，不随包分发、不进 PATH。
- 每次构建同时生成 `SHA256SUMS`（每个归档一行）；Release 只需上传 6 个归档加 `SHA256SUMS`。
- cargo-binstall 兼容：Release 归档用 Rust triple 命名（如 `jump-rs-v0.1.0-aarch64-apple-darwin.tar.gz`），或在 `Cargo.toml` 配 `[package.metadata.binstall]` 的 `pkg-url` 映射 os-arch 名；二选一，首次发布前定死。
- profile：预发布用 `[profile.dev]`（不 strip，保留调试信息）；正式版用 `[profile.prod]`（基于 release：`opt-level = 3`、`lto`、`codegen-units = 1`、`strip`，具体定义放 `Cargo.toml`）。
- 构建统一 `--locked`；`Cargo.lock` 必须入库；`rust-toolchain.toml` 固定工具链版本；所有 action 固定到 commit SHA。

**测试流程（按通道逐层加严）：**

| 通道 | 测试要求（全部通过才发布/晋级） |
|---|---|
| `dev` | 单元测试 + 冒烟测试（`--help`、`init` 输出、核心命令），6 平台全过才发 GitHub Release（Prerelease） |
| `alpha` | 单元测试 + 全量集成测试（在真实 shell 中 `eval "$(jump-rs init ...)"` 后验证 wrapper 行为） |
| `beta` | 在 alpha 基础上 + 6 平台原生端到端测试（安装脚本、升级、边界场景、回归用例集） |
| `rc` | 在 beta 基础上 + 包体安装测试：`.deb`（Debian/Ubuntu 容器）、`.rpm`（Rocky/Fedora 容器）、`jump-rs-bin`（Arch 容器）、`brew install` formula、Scoop/winget manifest 冒烟、Docker 镜像运行 |
| `stable` | 复用 rc 全量测试；发布后用**已发布产物**复验：从 GitHub Release 下载并校验 SHA256、`cargo install jump-rs --locked` 冒烟、各包管理器仓库安装冒烟 |

**正式版发布流程（`vX.Y.Z` tag 触发，job 间用 `needs` 串行，失败可单 job 重跑）：**

1. 校验 tag / 版本 / 分支归属；
2. 构建 6 平台二进制并跑单元 + 集成测试；
3. 创建 GitHub Release（`make_latest: true`），上传 6 个归档 + `SHA256SUMS`；
4. 构建各渠道包体：
   - Debian/Ubuntu：`cargo-deb` 生成 `jump-rs_X.Y.Z_amd64.deb`、`jump-rs_X.Y.Z_arm64.deb`
   - RHEL/Fedora/openSUSE：`cargo-generate-rpm` 生成 `jump-rs-X.Y.Z-1.x86_64.rpm`、`jump-rs-X.Y.Z-1.aarch64.rpm`（musl 静态，`Requires:` 为空）
   - Arch：生成 `PKGBUILD`（`jump-rs-bin`，指向本 release 的 `linux-amd64` 归档；`jump-rs-git` 可选，指向 `dev`）
   - Homebrew：`Formula/jump-rs.rb`（macos-arm64 / macos-amd64 / linux-arm64 / linux-amd64 四平台 url + sha256，`license any_of: ["MIT", "Apache-2.0"]`）
   - winget：`WowYouCanReallyDance.JumpRs` manifest（x64 + arm64，基于 `windows-*.zip`）
   - Scoop：`bucket/jump-rs.json`（64bit + arm64）
   - Docker：`ghcr.io/wowyoucanreallydance/jump-rs:X.Y.Z` 与 `:latest`（linux/amd64 + linux/arm64，静态 musl，`scratch`/distroless）
   - MacPorts：binary Portfile（`distfiles` 指向本 release 的 `macos-amd64`/`macos-arm64` 归档；`use_configure no`；`build {}`；`destroot` 里 `xinstall -m 0755`；`checksums` 填 sha256）
5. 对全部包体做全量测试 + 集成测试（rc 级要求）；
6. 测试通过后把 `.deb`/`.rpm` 等包体附加到 GitHub Release 资产；
7. 自动上传到各包管理器仓库（**仅正式版**）：
   - **crates.io**：Trusted Publishing（GitHub OIDC；crates.io 侧配置 owner `WowYouCanReallyDance`、repo `jump-rs`、workflow 文件名、environment `release`；job 需 `environment: release` + `permissions: id-token: write`；`cargo publish --locked`）；只发正式版
   - **cargo-binstall**：零额外动作，随 Release 资产自动可用
   - **Homebrew tap**：推送到 `WowYouCanReallyDance/homebrew-jump-rs`（fine-grained PAT，contents:write）；暂不提 `homebrew-core`
   - **winget**：向 `microsoft/winget-pkgs` 自动提 PR（fine-grained PAT + fork）
   - **Scoop**：推送到 `WowYouCanReallyDance/scoop-jump-rs`（bucket 仓库）
   - **AUR**：SSH 推送更新 `aur.archlinux.org/jump-rs-bin.git`（`jump-rs-bin`）；`jump-rs-git` 可选、低频
   - **自建 apt 源**：`jump-rs-repo`（或主仓库 `gh-pages`）下 `apt/` 目录，`reprepro`/`aptly` 生成索引 + GPG 签名 `InRelease`，`.deb` 进 `pool/`
   - **自建 dnf 源**：同仓库 `rpm/` 目录，`createrepo_c` 生成 `repodata/` + GPG 签名 `repomd.xml`，`.rpm` 放入
   - **ghcr.io**：`docker buildx build --push --platform linux/amd64,linux/arm64`
   - **MacPorts**：向 `macports/macports-ports` 提 PR（binary Portfile），或先推送自建 ports tree
   - **Nix**（可选，P3）：`flake.nix` 或 nixpkgs PR
8. 全部完成后核对 Release 资产与各仓库版本一致。若第 7 步某仓库失败：不回滚 GitHub Release，修复后重跑该 job 或按流程补发；crates.io 已发布版本不可覆盖，只能递增 Z 重发。

**明确不做：**

- **AppImage**：不提供。CLI 已有静态单文件二进制 + tar.gz；AppImage 面向桌面 GUI、依赖 FUSE/`libfuse2`、arm64 支持不完整。
- Snap、Flatpak、Chocolatey：不提供。
- Debian/Ubuntu/Fedora 官方源、Homebrew core：短期不提交；Homebrew core 等用户量上来再考虑。
- `jump` 作为二进制名/包名：不使用（与 gsamokovarov/jump 冲突）；项目名、crate 名、仓库名、二进制名统一为 `jump-rs`。

**凭据与权限（GitHub Secrets / Environments）：**

| Secret / 配置 | 用途 |
|---|---|
| `HOMEBREW_TAP_TOKEN` | fine-grained PAT，`homebrew-jump-rs` contents:write |
| `WINGET_TOKEN` | fine-grained PAT，fork + 向 winget-pkgs 提 PR |
| `SCOOP_TOKEN` | fine-grained PAT，`scoop-jump-rs` contents:write |
| `AUR_SSH_KEY` | AUR SSH 私钥（推送 `jump-rs-bin.git`） |
| `REPO_GPG_PRIVATE_KEY` / `REPO_GPG_PASSPHRASE` | apt / dnf 仓库签名 |
| `GITHUB_TOKEN` | workflow 内置：GitHub Release、ghcr.io（`packages: write`） |
| crates.io | 不需要长期 token：Trusted Publishing（OIDC） |

- 以上 secrets 统一放在 `environment: release` 中（可加 required reviewers），只有正式版发布 job 能访问；PR 触发的 CI 禁止访问发布 secrets。
- 权限最小化：顶层默认 `contents: read`；build job 只读；publish job 才按需给 `contents: write` / `id-token: write` / `packages: write`。
- 并发控制：`concurrency: { group: release-${{ github.ref }}, cancel-in-progress: false }`。
- Workflow 划分：`ci.yml`（PR/push 检查）、`release.yml`（tag 触发，包含构建→测试→GitHub Release→包体→仓库发布全链路）。
