#!/usr/bin/env bash
# 全量集成测试（alpha+）：在真实 shell 中加载 `jump-rs init <shell>`，验证 jump-rs / jp 包装函数行为。
# 用法: scripts/shell-integration-test.sh <binary> [shell ...]
#   shell 可选: bash zsh sh ksh fish csh powershell；缺省自动探测当前系统可用的 shell。
#   二进制所在目录会被加入 PATH（要求可执行文件名为 jump-rs / jump-rs.exe）。
set -euo pipefail

bin="${1:?usage: shell-integration-test.sh <binary> [shell...]}"
shift || true
bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"
bin_dir="$(dirname "$bin")"
script_dir="$(cd "$(dirname "$0")" && pwd)"

work="$(mktemp -d)"
work="$(cd "$work" && pwd -P)"
trap 'rm -rf "$work"' EXIT
export JUMP_HOME="$work/home"
export PATH="$bin_dir:$PATH"

# 目标目录带 marker 文件：用 marker 是否存在判定 cd 是否成功，避免不同 shell / 系统的路径格式差异
mkdir -p "$work/a" "$work/b"
echo "target-a" > "$work/a/marker.txt"

shells=("$@")
if [[ ${#shells[@]} -eq 0 ]]; then
  for candidate in bash zsh sh ksh fish csh powershell; do
    if command -v "$candidate" >/dev/null 2>&1; then
      shells+=("$candidate")
    fi
  done
fi

fail() {
  echo "::error title=shell-integration-test ($1)::$2" >&2
  echo "shell-integration-test FAIL [$1]: $2" >&2
  exit 1
}

run_and_report() {
  # $1=shell 名  $2=要执行的脚本文件
  local shell="$1" script="$2" out rc=0
  out="$("$shell" "$script" 2>&1)" || rc=$?
  if [[ $rc -ne 0 ]]; then
    echo "$out" >&2
    local summary
    summary="$(printf '%s' "$out" | tr '\n' ' ' | cut -c1-300)"
    fail "$shell" "退出码 $rc: $summary"
  fi
  echo "shell-integration-test OK: $shell"
}

test_posix_like() {
  # bash / zsh / sh / ksh
  local shell="$1" tag="it_$1" script="$work/it_$1.sh"
  cat > "$script" <<EOF
eval "\$(jump-rs init $shell)"
cd "$work" || exit 10
jump-rs -m $tag "$work/a" >/dev/null || exit 11
if [ -f marker.txt ]; then exit 12; fi
list_out="\$(jump-rs --list)" || exit 13
case "\$list_out" in *$tag*) ;; *) exit 13 ;; esac
if [ -f marker.txt ]; then exit 14; fi
jump-rs $tag || exit 15
if [ ! -f marker.txt ]; then exit 16; fi
cd "$work" || exit 17
jp $tag || exit 18
if [ ! -f marker.txt ]; then exit 19; fi
EOF
  run_and_report "$shell" "$script"
}

test_fish() {
  local tag="it_fish" script="$work/it_fish.fish"
  cat > "$script" <<EOF
jump-rs init fish | source
cd "$work"; or exit 10
jump-rs -m $tag "$work/a" >/dev/null; or exit 11
if test -f marker.txt; exit 12; end
jump-rs --list > list_out.txt; or exit 13
grep -q $tag list_out.txt; or exit 13
if test -f marker.txt; exit 14; end
jump-rs $tag; or exit 15
if not test -f marker.txt; exit 16; end
cd "$work"; or exit 17
jp $tag; or exit 18
if not test -f marker.txt; exit 19; end
EOF
  run_and_report fish "$script"
}

test_csh() {
  local tag="it_csh" script="$work/it_csh.csh"
  cat > "$script" <<EOF
eval "\`jump-rs init csh\`"
cd "$work"
command jump-rs -m $tag "$work/a" > /dev/null
if ( -f marker.txt ) exit 12
command jump-rs --list > list_out.txt
if ( \$status != 0 ) exit 13
grep -q $tag list_out.txt
if ( \$status != 0 ) exit 13
if ( -f marker.txt ) exit 14
jump-rs $tag
if ( ! -f marker.txt ) exit 16
cd "$work"
jp $tag
if ( ! -f marker.txt ) exit 19
EOF
  run_and_report csh "$script"
}

for shell in "${shells[@]}"; do
  case "$shell" in
    bash | zsh | sh | ksh) test_posix_like "$shell" ;;
    fish) test_fish ;;
    csh) test_csh ;;
    powershell)
      command -v pwsh >/dev/null 2>&1 || fail powershell "未找到 pwsh"
      ps1="$script_dir/shell-integration-test.ps1"
      if command -v cygpath >/dev/null 2>&1; then
        ps1="$(cygpath -w "$ps1")"
      fi
      ps_out="$(pwsh -NoProfile -File "$ps1" 2>&1)" || {
        echo "$ps_out" >&2
        fail powershell "退出码: $(printf '%s' "$ps_out" | tr '\n' ' ' | cut -c1-300)"
      }
      echo "shell-integration-test OK: powershell"
      ;;
    *) fail "$shell" "不支持的 shell" ;;
  esac
done

echo "shell-integration-test ALL OK"
