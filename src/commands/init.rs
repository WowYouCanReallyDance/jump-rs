use clap_complete::Shell;

use crate::cli::InitShell;
use crate::shell;

/// 输出 shell 集成脚本：jump-rs/jp 包装函数（cd 能力）+ 补全脚本，
/// 一次 `eval "$(jump-rs init <shell>)"` 全部生效。
pub fn run(shell: InitShell) {
    // PowerShell 要求 `using namespace` 必须出现在任何语句之前，
    // 因此 powershell 先输出补全脚本（以 using 开头），再输出包装函数。
    if matches!(shell, InitShell::Powershell) {
        if let Some(completion) = completion_shell(shell) {
            print!("{}", super::completion::generate_completion(completion));
        }
        if let Some(script) = shell::init::wrapper(shell) {
            print!("{script}");
        }
        return;
    }
    if let Some(script) = shell::init::wrapper(shell) {
        print!("{script}");
    }
    if let Some(completion) = completion_shell(shell) {
        print!("{}", super::completion::generate_completion(completion));
    }
}

/// 支持补全的 shell 映射；sh/ksh/csh 无补全系统，仅提供包装函数。
fn completion_shell(shell: InitShell) -> Option<Shell> {
    match shell {
        InitShell::Bash => Some(Shell::Bash),
        InitShell::Zsh => Some(Shell::Zsh),
        InitShell::Fish => Some(Shell::Fish),
        InitShell::Powershell => Some(Shell::PowerShell),
        InitShell::Sh | InitShell::Ksh | InitShell::Csh => None,
    }
}
