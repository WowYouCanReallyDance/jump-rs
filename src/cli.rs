use clap::{Parser, Subcommand, ValueEnum};

/// 用助记词 tag 快速跳转本地目录
#[derive(Parser, Debug)]
#[command(name = "jump", version, about, long_about = None)]
pub struct Cli {
    /// 用 tag 标记目录：jump -m <tag> <path>
    #[arg(short = 'm', long = "mark", value_names = ["TAG", "PATH"], num_args = 2)]
    pub mark: Option<Vec<String>>,

    /// 显示 tag→path 列表
    #[arg(short = 'l', long = "list")]
    pub list: bool,

    /// 要跳转的助记词 tag（可带 #N 选择第 N 个路径）
    #[arg(value_name = "TAG")]
    pub tag: Option<String>,

    /// 显式路径选择（补全选中使用）：tag#N 或 #N
    #[arg(value_name = "SELECTOR")]
    pub selector: Option<String>,

    /// 仅打印目标路径（shell 集成内部使用）
    #[arg(long, hide = true)]
    pub print: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// 输出 shell 集成脚本（jump/jp 包装函数 + 补全）
    Init {
        /// 目标 shell
        shell: InitShell,
    },

    /// 输出补全脚本（含 tag 动态补全）
    Completion {
        /// 目标 shell
        shell: clap_complete::Shell,
    },

    /// 动态补全候选查询（shell 钩子内部调用）
    #[command(hide = true, name = "__complete")]
    Complete {
        /// 当前已输入的参数
        partial: Vec<String>,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum InitShell {
    Sh,
    Bash,
    Zsh,
    Fish,
    Ksh,
    Csh,
    Powershell,
}
