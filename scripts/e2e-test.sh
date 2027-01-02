#!/usr/bin/env bash
# 原生端到端测试（beta+）：安装（复制二进制到 PATH + 加载 init 脚本）、升级（替换二进制保留数据）、
# 边界场景、回归用例集。可在 Linux / macOS / Windows(Git Bash) 上运行。
# 用法: scripts/e2e-test.sh <binary>
set -euo pipefail

bin="${1:?usage: e2e-test.sh <binary>}"
bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"

work="$(mktemp -d)"
work="$(cd "$work" && pwd -P)"
trap 'rm -rf "$work"' EXIT

fail() {
  echo "::error title=e2e-test::$*" >&2
  echo "e2e-test FAIL: $*" >&2
  exit 1
}

expect_fail() {
  # 用法: expect_fail <描述> <命令...>
  local desc="$1"
  shift
  if "$@" >/dev/null 2>&1; then
    fail "预期失败但成功: $desc"
  fi
}

expect_ok() {
  # 用法: expect_ok <描述> <命令...>
  local desc="$1"
  shift
  if ! "$@" >/dev/null 2>&1; then
    fail "预期成功但失败: $desc"
  fi
}

# ---------- 1. 安装：复制二进制到 PATH ----------
install_dir="$work/install/bin"
mkdir -p "$install_dir" "$work/home" "$work/start" "$work/a" "$work/b" "$work/c"
install_name="jump-rs"
if [[ "$bin" == *.exe ]]; then
  install_name="jump-rs.exe"
fi
cp "$bin" "$install_dir/$install_name"
chmod +x "$install_dir/$install_name" 2>/dev/null || true
export PATH="$install_dir:$PATH"
export JUMP_HOME="$work/home"

expect_ok "--version" jump-rs --version
[[ "$(jump-rs --version)" == *jump-rs* ]] || fail "--version 输出异常"

# 安装 init 脚本并在真实 shell 中验证跳转（Windows 上为 bash）
echo "target-a" > "$work/a/marker.txt"
case "${OSTYPE:-}" in
  msys* | cygwin*) install_shells=("bash") ;;
  darwin*) install_shells=("bash" "zsh") ;;
  *) install_shells=("bash" "sh") ;;
esac
for shell in "${install_shells[@]}"; do
  command -v "$shell" >/dev/null 2>&1 || continue
  script="$work/install_$shell.sh"
  cat > "$script" <<EOF
eval "\$(jump-rs init $shell)"
cd "$work/start" || exit 20
jump-rs -m install_$shell "$work/a" >/dev/null || exit 21
jump-rs install_$shell || exit 22
if [ ! -f marker.txt ]; then exit 23; fi
EOF
  "$shell" "$script" || fail "安装后 shell 集成失败 ($shell)"
done

# ---------- 2. 升级：替换二进制后数据保留 ----------
jump-rs -m upgrade "$work/a" >/dev/null
expect_ok "upgrade 跳转" jump-rs --print upgrade
before="$(jump-rs --print upgrade)"
# 模拟升级安装：用同一二进制覆盖安装路径
cp "$bin" "$install_dir/$install_name"
chmod +x "$install_dir/$install_name" 2>/dev/null || true
after="$(jump-rs --print upgrade)"
[[ "$before" == "$after" ]] || fail "升级后数据未保留: $before != $after"
list_out="$(jump-rs --list)"
[[ "$list_out" == *upgrade* ]] || fail "升级后 --list 缺少 upgrade"

# ---------- 3. 边界场景 ----------
expect_fail "空 tag 标记" jump-rs -m "" "$work/a"
expect_fail "以 - 开头的 tag" jump-rs -m "-bad" "$work/a"
expect_fail "含 # 的 tag" jump-rs -m "a#b" "$work/a"
expect_fail "不存在的 tag 跳转" jump-rs --print no_such_tag
expect_fail "越界选择器 tag#9" jump-rs --print 'upgrade#9'
expect_fail "非法选择器" jump-rs --print upgrade 'other#x'
expect_fail "未知子命令" jump-rs definitely-not-a-command

# 不存在的路径：按词法规范化后写入，不要求目录已存在
ghost="$work/ghost/../ghost-dir"
jump-rs -m ghost "$ghost" >/dev/null
ghost_out="$(jump-rs --print ghost)"
[[ -n "$ghost_out" && "$ghost_out" != *".."* ]] || fail "不存在路径未规范化: $ghost_out"

# 空数据目录：--list 正常返回空提示
empty_home="$work/empty_home"
out="$(JUMP_HOME="$empty_home" jump-rs --list)"
[[ -n "$out" ]] || fail "空 store --list 无输出"
if [[ -f "$empty_home/store.json" ]]; then
  fail "空 store --list 不应创建 store.json"
fi

# ---------- 4. 回归用例集 ----------
# 一对多轮换
jump-rs -m hack "$work/a" >/dev/null
jump-rs -m hack "$work/b" >/dev/null
jump-rs -m hack "$work/c" >/dev/null
p1="$(jump-rs --print hack)"
p2="$(jump-rs --print hack)"
p3="$(jump-rs --print hack)"
p4="$(jump-rs --print hack)"
[[ "$p1" != "$p2" && "$p2" != "$p3" && "$p1" != "$p3" ]] || fail "多路径未轮换: $p1 / $p2 / $p3"
[[ "$p1" == "$p4" ]] || fail "轮换未回到起点: $p1 != $p4"

# tag#N 精确选择（热度降序编号，从 0 起）
sel0="$(jump-rs --print 'hack#0')"
sel1="$(jump-rs --print 'hack#1')"
[[ "$sel0" != "$sel1" ]] || fail "tag#0 与 tag#1 指向同一路径"
[[ "$sel0" == "$p1" || "$sel1" == "$p1" ]] || fail "选择器结果不在已标记路径中"

# 双参数选择器形式（补全选中）
two="$(jump-rs --print hack 'hack#0')"
[[ "$two" == "$(jump-rs --print 'hack#0')" ]] || fail "双参数选择器结果不一致"

# mark 幂等
list_before="$(jump-rs --list)"
jump-rs -m hack "$work/a" >/dev/null
list_after="$(jump-rs --list)"
count_before="$(printf '%s\n' "$list_before" | grep -c 'hack' || true)"
count_after="$(printf '%s\n' "$list_after" | grep -c 'hack' || true)"
[[ "$count_before" == "$count_after" ]] || fail "重复 mark 未幂等"

# --list 表格包含 tag / path / heat（路径格式用二进制自身 --print 的输出比对，兼容 Windows 路径风格）
list_out="$(jump-rs --list)"
[[ "$list_out" == *hack* ]] || fail "--list 缺少 hack"
[[ "$list_out" == *"$p1"* ]] || fail "--list 缺少路径"

# 默认跳转（不带 --print）只输出提示，不打印路径
stderr_file="$work/stderr.txt"
stdout_file="$work/stdout.txt"
jump-rs hack >"$stdout_file" 2>"$stderr_file"
[[ ! -s "$stdout_file" ]] || fail "无 --print 时 stdout 应为空"
[[ -s "$stderr_file" ]] || fail "无 --print 时应在 stderr 输出提示"

# 动态补全：热度降序 + 模糊子序列（大小写不敏感）
comp="$(jump-rs __complete HA)"
[[ "$comp" == hack* ]] || fail "__complete 模糊匹配失败"
rows="$(jump-rs __complete '')"
[[ -n "$rows" ]] || fail "__complete 空前缀无候选"

# 多语言：LC_ALL 切换 help 语言
en_help="$(LC_ALL=en_US.UTF-8 jump-rs --help)"
[[ "${en_help,,}" == *mark* ]] || fail "英文 help 异常"
zh_help="$(LC_ALL=zh_CN.UTF-8 jump-rs --help)"
[[ "$zh_help" == *标记* ]] || fail "中文 help 异常"

echo "e2e-test OK: $bin"
