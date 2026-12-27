当前项目是基于 rust edition = "2024" 的一个名为 jump 的 cli-app 项目，以下是它的要求和功能：
jump 是一个可以方便地使用助记词 tag 跳转到本地目录的应用。下面我将详细描述 jump 的功能和命令行方式：
1. cli support 基于 crate clap，async 采用 crate tokio，并使用 clapfig 来做配置和数据存储，无daemon process；
2. jump 支持 Windows、macOS 和 Linux 三大操作系统和 amd64、arm64 指令集架构，但是对 macOS 和 Linux 的支持级别是 tier1，所有一切功能和稳定性都以 tier1 支持为准，在跨平台场景下产生冲突时 tier1 优先保障；
3. 配置和数据存储的文件默认存储在用户家目录下的`.jump`目录中；
4. 主命令是 `jump`，命令简写/短命令为 `jp`；
5. 命令`jump xxx`(`jump`同`jp`)跳转到对应目录（纯二进制cli-app可能无法实现，需要外部shell配合实现cd，可参考当前项目中的代码及实现），其中`xxx`是助记词tag；可以根据键入的助记词 tag 按下 tab 键列出基于热度优先的列表并自动补全，补全列表内容支持根据未完成的助记词 tag 模糊搜索；
6. 命令`jump --mark xxx path`(`--mark`同`-m`)用 tag 标记目录，其中`path`就是目录路径，可以是绝对路径、也可以是相对路径或当前目录下的某个目录；助记词 tag 和目录优先一对一，可以一对多，一对多时基于热度优先策略跳转到目标目录；
7. 命令`jump --list`(`--list`同`-l`)显示 tag-path 列表；
8. 命令`jump --help`(`--help`同`-h`)显示帮助信息；
9. 支持shell补全提示，含参数值的动态补全，支持sh、bash、zsh、fish、ksh、csh、PowerShell等等常见shell；补全可以参考当前目录中的代码实现，但是这个项目是上一个叫pjman的项目复制出来的，大部分代码都要做清理；
10. rust代码采用最新的社区工程化最优风格，例如原代码中的`mod.rs`就不太好，是旧的写法，应该采用'file name is mod name'的风格；
11. 先规划项目目标及实现路径，然后阅读当前项目下的源码，找出可以借鉴的内容，再做深度清理删掉所有无关内容，最后进行项目开发实现；还有`Cargo.toml`中的一些无关内容都清理掉，例如数据库相关的依赖和日志等等。