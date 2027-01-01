//! `jump-rs init <shell>` 输出的包装函数部分（命令模块会追加补全脚本）。
//!
//! 子进程无法改变父 shell 的 cwd，因此包装函数拦截 `jump-rs|jp <tag>`，
//! 改为 `cd $(jump-rs --print <tag>)`，其余命令（mark/list/init/completion）原样转发。
//! `jp` 定义为转发到 `jump-rs` 的短命令，两者能力完全一致。

use crate::cli::InitShell;

pub fn wrapper(shell: InitShell) -> Option<&'static str> {
    match shell {
        InitShell::Sh | InitShell::Ksh => Some(POSIX_ALIAS),
        InitShell::Bash | InitShell::Zsh => Some(POSIX_FUNC),
        InitShell::Fish => Some(FISH),
        InitShell::Csh => Some(CSH),
        InitShell::Powershell => Some(POWERSHELL),
    }
}

/// bash / zsh：函数名支持连字符，直接定义 `jump-rs`。
const POSIX_FUNC: &str = r#"# jump-rs shell integration
jump-rs() {
  case "$1" in
    init|completion|-*) command jump-rs "$@"; return ;;
  esac
  if [ $# -gt 0 ]; then
    dir=$(command jump-rs --print "$@") || return $?
    if [ -n "$dir" ]; then cd "$dir" || return; return 0; fi
  fi
  command jump-rs "$@"
}
jp() { jump-rs "$@"; }
"#;

/// sh / ksh：POSIX 函数名不允许连字符，使用 `jump_rs` 函数 + `jump-rs` 别名。
/// 注意：ksh 会在 `command` 后仍做别名展开，需用 `\jump-rs` 阻止展开才能调用到外部二进制。
const POSIX_ALIAS: &str = r#"# jump-rs shell integration
jump_rs() {
  case "$1" in
    init|completion|-*) command \jump-rs "$@"; return ;;
  esac
  if [ $# -gt 0 ]; then
    dir=$(command \jump-rs --print "$@") || return $?
    if [ -n "$dir" ]; then cd "$dir" || return; return 0; fi
  fi
  command \jump-rs "$@"
}
alias jump-rs='jump_rs'
jp() { jump_rs "$@"; }
"#;

const FISH: &str = r#"# jump-rs shell integration
function jump-rs
    if test (count $argv) -gt 0
        and not string match -qr '^-' -- $argv[1]
        and not contains -- $argv[1] init completion
        set -l dir (command jump-rs --print $argv 2>/dev/null)
        if test -n "$dir"
            cd "$dir"
            return
        end
    end
    command jump-rs $argv
end

function jp
    jump-rs $argv
end
"#;

/// csh：输出必须保持单行（csh 的 eval 会把多行输出合并成一行，注释行会吞掉后续命令）。
/// 仅支持跳转；标记/列表请直接使用 `\jump-rs -m ...` / `\jump-rs -l`。
/// 用 `\jump-rs`（反斜杠引用）阻止别名递归展开，兼容没有 `command` 内建的 bsd-csh。
const CSH: &str = r#"alias jump-rs 'cd `\jump-rs --print \!*`'; alias jp 'jump-rs \!*'
"#;

const POWERSHELL: &str = r#"# jump-rs shell integration (powershell)
function jump-rs {
    param([Parameter(ValueFromRemainingArguments = $true)] $Args)
    # 函数名与二进制同名，需按 Application 类型解析外部可执行文件，避免递归调用自身
    $exe = (Get-Command -Name jump-rs -CommandType Application | Select-Object -First 1).Source
    if ($Args.Count -ge 1 -and $Args[0] -notmatch '^-' -and $Args[0] -notin @('init', 'completion')) {
        $dir = & $exe --print @Args 2>$null
        if ($LASTEXITCODE -eq 0 -and $dir) { Set-Location $dir; return }
    }
    & $exe @Args
}
Set-Alias -Name jp -Value jump-rs
"#;
