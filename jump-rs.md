当前项目是基于 rust edition = "2024" 的一个名为 jump-rs 的 cli-app 项目（主命令 `jump-rs`，短命令 `jp`），以下是它的要求和功能：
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