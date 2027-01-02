//! 补全脚本生成：静态补全来自 clap_complete，动态 tag 补全按 shell 叠加。

use clap_complete::{Shell, generate};
use unicode_width::UnicodeWidthStr;

use crate::{cli, i18n};

pub fn run(shell: Shell) {
    print!("{}", generate_completion(shell));
}

pub fn generate_completion(shell: Shell) -> String {
    match shell {
        Shell::Bash => bash_completion(),
        Shell::Zsh => zsh_completion(),
        Shell::Fish => fish_completion(),
        Shell::PowerShell => powershell_completion(),
        _ => static_completion(shell),
    }
}

/// 生成静态补全，并剔除隐藏子命令 `__complete` 的候选。
fn static_completion(shell: Shell) -> String {
    let mut cmd = cli::localized_command();
    let mut buf = Vec::new();
    generate(shell, &mut cmd, "jump-rs", &mut buf);
    let text = String::from_utf8_lossy(&buf).to_string();

    text.lines()
        .filter(|line| !is_hidden_candidate(shell, line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_hidden_candidate(shell: Shell, line: &str) -> bool {
    match shell {
        Shell::Zsh => line.trim_start().starts_with("'__complete:"),
        Shell::Fish => line.contains("-a \"__complete\""),
        Shell::PowerShell => line.contains("[CompletionResult]::new('__complete'"),
        Shell::Elvish => line.trim_start().starts_with("cand __complete "),
        _ => false,
    }
}

// ---------- bash ----------

/// bash 补全：clap_complete 的 bash 输出不含动态值补全，这里手写完整补全。
fn bash_completion() -> String {
    r##"# bash completion for jump-rs / jp
_jump() {
    local cur prev
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"

    case "$prev" in
        init)
            COMPREPLY=( $(compgen -W "sh bash zsh fish ksh csh powershell" -- "$cur") )
            return 0
            ;;
        completion)
            COMPREPLY=( $(compgen -W "bash zsh fish powershell elvish" -- "$cur") )
            return 0
            ;;
    esac

    local in_mark=0 i
    for ((i=1; i < COMP_CWORD; i++)); do
        if [[ "${COMP_WORDS[i]}" == "-m" || "${COMP_WORDS[i]}" == "--mark" ]]; then
            in_mark=1
            break
        fi
    done

    if [[ $in_mark -eq 1 ]]; then
        if [[ "$prev" == "-m" || "$prev" == "--mark" ]]; then
            COMPREPLY=( $(command jump-rs __complete "$cur" 2>/dev/null | cut -f1 | awk '!seen[$0]++') )
        else
            COMPREPLY=( $(compgen -d -- "$cur") )
        fi
        return 0
    fi

    if [[ "$cur" == -* ]]; then
        COMPREPLY=( $(compgen -W "-m --mark -l --list -h --help --version" -- "$cur") )
        return 0
    fi

    if [[ $COMP_CWORD -eq 1 ]]; then
        COMPREPLY=( $(compgen -W "init completion" -- "$cur") )
        # 一对多 tag 附 #N 选择符（编号从 0 起），选中即精确跳转
        COMPREPLY+=( $(command jump-rs __complete "$cur" 2>/dev/null | awk -F'\t' '{ if ($4>1) printf "%s#%d\n", $1, $3; else print $1 }') )
        return 0
    fi

    return 0
}

complete -F _jump -o default jump-rs jp
"##
    .to_string()
}

// ---------- zsh ----------

/// zsh 补全：tag/子命令/路径列表由 `_describe` 渲染为列对齐的
/// `候选 -- 说明` 列表；选项列表用内建 `compadd` 行优先打包布局，
/// 将长/短选项成对排在同一行且保持交替切换顺序。
/// 所有分支都保证候选非空，杜绝回落 `_default` 文件补全。
fn zsh_completion() -> String {
    let command_entries = [
        ("init", i18n::t("cli.sub.init")),
        ("completion", i18n::t("cli.sub.completion")),
        ("help", i18n::t("cli.sub.help")),
    ]
    .into_iter()
    .map(|(name, desc)| format!("            '{name}:{}'", zsh_describe_escape(desc)))
    .collect::<Vec<_>>()
    .join("\n");

    let option_descs: Vec<String> = [
        "cli.arg.mark",
        "cli.arg.list",
        "cli.opt.help",
        "cli.opt.version",
    ]
    .into_iter()
    .map(|key| format!("-- {}", i18n::t(key)))
    .collect();
    let option_desc_lines = option_descs
        .iter()
        .map(|desc| format!("        '{}'", zsh_single_quote(desc)))
        .collect::<Vec<_>>()
        .join("\n");
    let option_bases = option_descs
        .iter()
        .map(|desc| UnicodeWidthStr::width(desc.as_str()).to_string())
        .collect::<Vec<_>>()
        .join(" ");

    ZSH_COMPLETION
        .replace("__JUMP_COMMAND_ENTRIES__", &command_entries)
        .replace("__JUMP_OPTION_DESCS__", &option_desc_lines)
        .replace("__JUMP_OPTION_BASES__", &option_bases)
}

fn zsh_single_quote(text: &str) -> String {
    text.replace('\'', "'\\''")
}

fn zsh_describe_escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ':' => out.push_str("\\:"),
            '\'' => out.push_str("'\\''"),
            _ => out.push(ch),
        }
    }
    out
}

const ZSH_COMPLETION: &str = r##"#compdef jump-rs jp
# jump 补全：
#   - tag/子命令/路径列表经 _describe 渲染，候选与说明按列对齐
#   - 选项列表用 compadd 行优先打包布局，长/短选项成对成列

_jump() {
    local cur prev in_mark w
    cur="${words[CURRENT]}"
    prev="${words[CURRENT-1]}"
    in_mark=0
    for w in $words; do
        [[ "$w" == "-m" || "$w" == "--mark" ]] && in_mark=1
    done

    # --mark 的 tag 值：裸 tag
    if [[ "$prev" == "-m" || "$prev" == "--mark" ]]; then
        _jump_list 0 1
        return
    fi
    # --mark 的 path 值：目录
    if (( in_mark )); then
        _jump_dirs
        return
    fi
    # 子命令参数
    if [[ "$prev" == "init" ]]; then
        compadd -V jump -- sh bash zsh fish ksh csh powershell
        return
    fi
    if [[ "$prev" == "completion" ]]; then
        compadd -V jump -- bash zsh fish powershell elvish
        return
    fi
    # 选项
    if [[ "$cur" == -* ]]; then
        _jump_options
        return
    fi
    # 第一个位置参数：tag 行 + 子命令
    if (( CURRENT == 2 )); then
        _jump_list 1 0
        return
    fi
    # tag 之后的显式路径选择；未知词重新列出全部 tag（保证候选非空，杜绝文件回退）
    if _jump_after_tag; then
        return
    fi
    _jump_list 1 0
}

# 生成 tag（可附带子命令）候选，交给 _describe 按列对齐显示：
# 候选 = tag / tag#N（仅一对多时编号，从 0 起），说明 = 目录。
# plain=1 时仅裸 tag（-m 场景）；with_commands=1 时追加 init/completion/help。
# __complete 每行 4 个 TAB 字段：tag、path、编号、总数。
_jump_list() {
    local with_commands="$1" plain="$2" out tag dir idx cnt cand esc_c esc_d
    local -a entries
    out=$(command jump-rs __complete "$cur" 2>/dev/null)
    [[ -z "$out" ]] && out=$(command jump-rs __complete "" 2>/dev/null)
    while IFS=$'\t' read -r tag dir idx cnt; do
        if (( plain )); then
            (( idx == 0 )) || continue
            cand="$tag"
        elif (( cnt > 1 )); then
            cand="${tag}#${idx}"
        else
            cand="$tag"
        fi
        esc_c="${cand//\\/\\\\}"; esc_c="${esc_c//:/\\:}"
        esc_d="${dir//\\/\\\\}"; esc_d="${esc_d//:/\\:}"
        entries+=("${esc_c}:${esc_d}")
    done <<< "$out"
    if (( with_commands )); then
        entries+=(
__JUMP_COMMAND_ENTRIES__
        )
    fi
    (( ${#entries} )) && _describe -t values 'tag' entries -V jump
}

# 选项补全：长/短选项成对显示在一行，TAB 菜单按 --mark、-m、--list、-l ... 顺序切换。
# 采用行优先打包布局（packed rows）：8 个真实候选按「长、短」交替添加，
# 每对之间插入一个带描述显示串的空匹配（-E）作为第三列。
_jump_options() {
    compstate[list]="${compstate[list]} packed rows"
    local -a longs shorts descs bases disps
    longs=(--mark --list --help --version)
    shorts=(-m -l -h -V)
    descs=(
__JUMP_OPTION_DESCS__
    )
    # descs 的显示宽度（东亚宽字符按 2 列计），用于把描述补齐到整行宽度
    bases=(__JUMP_OPTION_BASES__)
    local cols=${COLUMNS:-80}
    local target=$(( cols - 17 )) # 9(长选项列) + 2(短选项列) + 6(列间距)
    local i pad
    for i in 1 2 3 4; do
        compadd -2V jump -- ${longs[$i]}
        compadd -2V jump -- ${shorts[$i]}
        pad=$(( target - bases[$i] ))
        (( pad < 0 )) && pad=0
        disps=("${descs[$i]}${(l:$pad:: :)x}")
        compadd -E 1 -V jump -d disps
    done
}

# tag 之后的显式路径选择：列出该 tag 的 tag/tag#N 行（编号从 0 起），按列对齐
_jump_after_tag() {
    local prev="${words[CURRENT-1]}" out tag dir idx cnt cand esc_c esc_d
    local -a entries
    out=$(command jump-rs __complete "$prev" 2>/dev/null)
    while IFS=$'\t' read -r tag dir idx cnt; do
        [[ "$tag" == "$prev" ]] || continue
        if (( cnt > 1 )); then
            cand="${tag}#${idx}"
        else
            cand="$tag"
        fi
        esc_c="${cand//\\/\\\\}"; esc_c="${esc_c//:/\\:}"
        esc_d="${dir//\\/\\\\}"; esc_d="${esc_d//:/\\:}"
        entries+=("${esc_c}:${esc_d}")
    done <<< "$out"
    (( ${#entries} )) || return 1
    _describe -t values 'tag' entries -V jump
}

_jump_dirs() {
    local -a dirs
    dirs=("$cur"*/(N))
    compadd -V jump -- $dirs
}

if [ "$funcstack[1]" = "_jump" ]; then
    _jump "$@"
else
    _jump_compdef() {
        if (( $+functions[compdef] )); then
            compdef _jump jump-rs jp
            precmd_functions=(${precmd_functions:#_jump_compdef})
        fi
    }
    if (( $+functions[compdef] )); then
        compdef _jump jump-rs jp
    else
        precmd_functions+=("_jump_compdef")
    fi
fi
"##;

// ---------- fish ----------

fn fish_completion() -> String {
    let mut text = static_completion(Shell::Fish);
    text.push_str(FISH_DYNAMIC);
    // 为别名 jp 复制全部 complete 注册（条件函数按命令行词语判断，与命令名无关）
    let jp_lines = text
        .lines()
        .filter(|l| l.starts_with("complete -c jump-rs"))
        .map(|l| l.replace("-c jump-rs ", "-c jp "))
        .collect::<Vec<_>>()
        .join("\n");
    format!("{text}\n{jp_lines}\n")
}

const FISH_DYNAMIC: &str = r#"
# jump-rs 动态 tag 补全：一对多 tag 附 #N 选择符（编号从 0 起），选中即精确跳转
function __jump_complete
    command jump-rs __complete (commandline -ct) 2>/dev/null | \
        awk -F'\t' '{ if ($4>1) printf "%s#%d\t%s\n", $1, $3, $2; else printf "%s\t%s\n", $1, $2 }'
end
complete -c jump-rs -n "not __fish_seen_subcommand_from init completion" -f -k -a "(__jump_complete)"
"#;

// ---------- powershell ----------

fn powershell_completion() -> String {
    let text = static_completion(Shell::PowerShell);
    // 静态补全同时注册别名 jp
    let text = text.replacen("-CommandName 'jump-rs'", "-CommandName 'jump-rs','jp'", 1);
    format!("{text}\n{POWERSHELL_DYNAMIC}\n")
}

const POWERSHELL_DYNAMIC: &str = r#"
# jump-rs 动态 tag 补全（tooltip 展示路径；一对多 tag 附 #N 选择符，编号从 0 起）
Register-ArgumentCompleter -Native -CommandName jump-rs,jp -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    command jump-rs __complete $wordToComplete 2>$null | ForEach-Object {
        $parts = $_ -split "`t"
        if ([int]$parts[3] -gt 1) { $cand = "$($parts[0])#$($parts[2])" } else { $cand = $parts[0] }
        [System.Management.Automation.CompletionResult]::new($cand, $cand, 'ParameterValue', $parts[1])
    }
}
"#;
