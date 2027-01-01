#!/usr/bin/env bash
# 冒烟测试（dev 通道要求）：--help、init 输出、核心命令。
# 用法: scripts/smoke-test.sh <jump-rs 二进制路径>
set -euo pipefail

bin="${1:?usage: smoke-test.sh <binary>}"
bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
export JUMP_HOME="$work/home"

fail() {
  echo "::error title=smoke-test::$*" >&2
  echo "smoke-test FAIL: $*" >&2
  exit 1
}

# --help / --version
"$bin" --help >/dev/null || fail "--help"
"$bin" --version >/dev/null || fail "--version"

# init 输出：所有支持的 shell 均非空，且包含包装函数关键内容
# 注意：先捕获输出再匹配，避免大输出在 `| grep -q` 下触发 broken pipe
for shell in sh bash zsh fish ksh csh powershell; do
  out="$("$bin" init "$shell")" || fail "init $shell"
  [[ -n "$out" ]] || fail "init $shell 输出为空"
  case "$shell" in
    zsh) [[ "$out" == *"jump-rs()"* ]] || fail "init zsh 缺少 jump-rs 包装函数" ;;
    fish) [[ "$out" == *"function jump-rs"* ]] || fail "init fish 缺少 jump-rs 包装函数" ;;
    powershell) [[ "$out" == *"Set-Alias -Name jp"* ]] || fail "init powershell 缺少 jp 别名" ;;
    csh) [[ "$out" == *"alias jump-rs"* ]] || fail "init csh 缺少 jump-rs 别名" ;;
  esac
done

# completion 输出
for shell in bash zsh fish powershell elvish; do
  out="$("$bin" completion "$shell")" || fail "completion $shell"
  [[ -n "$out" ]] || fail "completion $shell 输出为空"
done

# 核心命令：mark / list / print / selector / __complete
mkdir -p "$work/a" "$work/b"
"$bin" -m work "$work/a" >/dev/null || fail "mark a"
"$bin" -m work "$work/b" >/dev/null || fail "mark b"
list_out="$("$bin" --list)" || fail "--list"
[[ "$list_out" == *work* ]] || fail "--list 缺少 work"
"$bin" --print work >/dev/null || fail "--print work"
"$bin" --print 'work#1' >/dev/null || fail "--print work#1"
comp_out="$("$bin" __complete w)" || fail "__complete"
[[ "$comp_out" == work* ]] || fail "__complete 缺少 work"

echo "smoke-test OK: $bin"
