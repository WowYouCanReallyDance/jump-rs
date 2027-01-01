use clap::{Arg, ArgAction, CommandFactory, Parser, Subcommand, ValueEnum};

use crate::i18n::t;

/// 用助记词 tag 快速跳转本地目录
#[derive(Parser, Debug)]
#[command(name = "jump-rs", version, about, long_about = None)]
pub struct Cli {
    /// 用 tag 标记目录：jump-rs -m <tag> <path>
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
    /// 输出 shell 集成脚本（jump-rs/jp 包装函数 + 补全）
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

fn help_arg() -> Arg {
    Arg::new("help")
        .short('h')
        .long("help")
        .action(ArgAction::Help)
        .help(t("cli.opt.help"))
}

/// 构造按当前 locale 翻译后的 clap 命令（用于解析帮助与生成静态补全）。
pub fn localized_command() -> clap::Command {
    let mut cmd = Cli::command()
        .about(t("cli.about"))
        .mut_arg("mark", |arg| arg.help(t("cli.arg.mark")))
        .mut_arg("list", |arg| arg.help(t("cli.arg.list")))
        .mut_arg("tag", |arg| arg.help(t("cli.arg.tag")))
        .mut_arg("selector", |arg| arg.help(t("cli.arg.selector")))
        .mut_arg("print", |arg| arg.help(t("cli.arg.print")))
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(
            Arg::new("help")
                .short('h')
                .long("help")
                .action(ArgAction::Help)
                .help(t("cli.opt.help")),
        )
        .arg(
            Arg::new("version")
                .short('V')
                .long("version")
                .action(ArgAction::Version)
                .help(t("cli.opt.version")),
        )
        .mut_subcommand("init", |sub| {
            sub.about(t("cli.sub.init"))
                .arg(help_arg())
                .mut_arg("shell", |arg| arg.help(t("cli.arg.shell")))
        })
        .mut_subcommand("completion", |sub| {
            sub.about(t("cli.sub.completion"))
                .arg(help_arg())
                .mut_arg("shell", |arg| arg.help(t("cli.arg.shell")))
        })
        .mut_subcommand("__complete", |sub| {
            sub.about(t("cli.sub.complete"))
                .mut_arg("partial", |arg| arg.help(t("cli.arg.partial")))
        });
    cmd.build();
    cmd.mut_subcommand("help", |sub| sub.about(t("cli.sub.help")))
}
