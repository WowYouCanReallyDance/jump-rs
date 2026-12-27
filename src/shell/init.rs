//! `jump init <shell>` 输出的包装函数部分（命令模块会追加补全脚本）。
//!
//! 子进程无法改变父 shell 的 cwd，因此包装函数拦截 `jump|jp <tag>`，
//! 改为 `cd $(jump --print <tag>)`，其余命令（mark/list/init/completion）原样转发。
//! `jp` 定义为转发到 `jump` 的函数，两者能力完全一致。

use crate::cli::InitShell;

pub fn wrapper(shell: InitShell) -> Option<&'static str> {
    match shell {
        InitShell::Sh | InitShell::Bash | InitShell::Zsh | InitShell::Ksh => Some(POSIX),
        InitShell::Fish => Some(FISH),
        InitShell::Csh => Some(CSH),
        InitShell::Powershell => Some(POWERSHELL),
    }
}

/// sh / bash / zsh / ksh 共用的 POSIX 包装。
const POSIX: &str = r#"# jump shell integration
jump() {
  case "$1" in
    init|completion|-*) command jump "$@"; return ;;
  esac
  if [ $# -gt 0 ]; then
    dir=$(command jump --print "$@") || return $?
    if [ -n "$dir" ]; then cd "$dir" || return; return 0; fi
  fi
  command jump "$@"
}
jp() { jump "$@"; }
"#;

const FISH: &str = r#"# jump shell integration
function jump
    if test (count $argv) -gt 0
        and not string match -qr '^-' -- $argv[1]
        and not contains -- $argv[1] init completion
        set -l dir (command jump --print $argv 2>/dev/null)
        if test -n "$dir"
            cd "$dir"
            return
        end
    end
    command jump $argv
end

function jp
    jump $argv
end
"#;

const CSH: &str = r#"# jump shell integration (csh)
# 仅支持跳转；标记/列表请直接使用 `command jump -m ...` / `command jump -l`
alias jump 'cd `command jump --print \!*`'
alias jp 'jump \!*'
"#;

const POWERSHELL: &str = r#"# jump shell integration (powershell)
function jump {
    param([Parameter(ValueFromRemainingArguments = $true)] $Args)
    if ($Args.Count -ge 1 -and $Args[0] -notmatch '^-' -and $Args[0] -notin @('init', 'completion')) {
        $dir = & jump --print @Args 2>$null
        if ($LASTEXITCODE -eq 0 -and $dir) { Set-Location $dir; return }
    }
    & jump @Args
}
Set-Alias -Name jp -Value jump
"#;
