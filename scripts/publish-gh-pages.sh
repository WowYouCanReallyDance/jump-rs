#!/usr/bin/env bash
# 更新 gh-pages 分支上的自建 apt 源、dnf 源与 MacPorts ports tree（仅正式版）。
# 需要环境变量: REPO, TAG, VERSION, DEBS_DIR, RPMS_DIR, PORTFILE,
#              REPO_GPG_PRIVATE_KEY, REPO_GPG_PASSPHRASE, GITHUB_TOKEN
set -euo pipefail

# 失败时输出注解（含行号、退出码与命令），便于在无法查看原始日志时定位
trap 'rc=$?; echo "::error title=publish-gh-pages failed (line $LINENO, exit $rc)::command: $BASH_COMMAND" >&2' ERR

: "${REPO:?}" "${TAG:?}" "${VERSION:?}" "${DEBS_DIR:?}" "${RPMS_DIR:?}" "${PORTFILE:?}"
: "${REPO_GPG_PRIVATE_KEY:?}" "${REPO_GPG_PASSPHRASE:?}" "${GITHUB_TOKEN:?}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

run_annotated() {
  # 执行命令并捕获输出；失败时把输出写入 GitHub Actions 注解，便于无法查看原始日志时定位
  local title="$1"
  shift
  local out rc=0
  out="$("$@" 2>&1)" || rc=$?
  if [[ $rc -ne 0 ]]; then
    echo "::error title=${title} (exit $rc)::$(printf '%s' "$out" | tr '\n' ' ' | cut -c1-900)" >&2
    echo "$out" >&2
    exit "$rc"
  fi
  if [[ -n "$out" ]]; then
    printf '%s\n' "$out"
  fi
}

# ---------- 导入 GPG 密钥并预设口令（供 reprepro / gpg 免交互签名） ----------
echo "==> importing GPG key"
export GNUPGHOME="$work/gnupg"
mkdir -p "$GNUPGHOME"
chmod 700 "$GNUPGHOME"
cat > "$GNUPGHOME/gpg-agent.conf" <<'EOF'
allow-preset-passphrase
allow-loopback-pinentry
EOF
gpgconf --kill gpg-agent >/dev/null 2>&1 || true
gpg --batch --import <<< "$REPO_GPG_PRIVATE_KEY"
gpgconf --launch gpg-agent
preset_bin="$(command -v gpg-preset-passphrase || true)"
if [[ -z "$preset_bin" ]]; then
  preset_bin="$(find /usr/lib/gnupg /usr/libexec/gnupg -maxdepth 1 -name gpg-preset-passphrase 2>/dev/null | head -1 || true)"
fi
if [[ -z "$preset_bin" ]]; then
  echo "::error::未找到 gpg-preset-passphrase（请安装 gnupg 完整组件）" >&2
  exit 1
fi
# 去掉 secret 可能携带的尾部换行（例如通过 echo 管道写入），否则缓存的 passphrase 不匹配
passphrase="$(printf '%s' "$REPO_GPG_PASSPHRASE" | tr -d '\r\n')"
# 从机器可读的 --with-colons 输出取 keygrip（grp 记录第 10 列）
keygrips="$(gpg --batch --with-colons --with-keygrip --list-secret-keys | awk -F: '$1=="grp"{print $10}')"
if [[ -z "$keygrips" ]]; then
  echo "::error title=publish-gh-pages::未解析到 GPG keygrip（私钥导入格式异常？）" >&2
  exit 1
fi
while read -r keygrip; do
  [[ -n "$keygrip" ]] || continue
  printf '%s' "$passphrase" | "$preset_bin" --preset "$keygrip"
done <<< "$keygrips"
# 自检：确认口令已缓存且可免交互签名（否则 reprepro 的 gpgme 签名会失败）
echo "sign-test" > "$work/sign-test.txt"
if ! sign_err="$(gpg --batch --yes --detach-sign --output "$work/sign-test.sig" "$work/sign-test.txt" 2>&1)"; then
  # 诊断：用 loopback 直接传口令，区分“口令错误”与“preset 未生效”
  if lb_err="$(printf '%s' "$passphrase" | gpg --batch --yes --pinentry-mode loopback --passphrase-fd 0 --detach-sign --output "$work/sign-test-lb.sig" "$work/sign-test.txt" 2>&1)"; then
    echo "::error title=GPG preset not effective (loopback sign OK)::preset 未生效但口令正确；keygrips=$(printf '%s' "$keygrips" | tr '\n' ',')" >&2
  else
    echo "::error title=GPG passphrase rejected::$(printf '%s' "$lb_err" | tr '\n' ' ' | cut -c1-500)" >&2
  fi
  exit 1
fi
key_id="$(gpg --batch --list-secret-keys --with-colons | awk -F: '$1=="fpr"{print $10; exit}')"
if [[ -z "$key_id" ]]; then
  echo "::error::无法解析 GPG 密钥指纹" >&2
  exit 1
fi
gpg --batch --armor --export "$key_id" > "$work/REPO-GPG-KEY.asc"

# ---------- 检出 gh-pages ----------
echo "==> fetching gh-pages"
site="$work/site"
# 与远端仓库使用相同的对象格式（仓库可能是 sha1 或 sha256，例如本仓库为 sha256），否则拉取/推送会报算法不匹配
object_format="$(git config --get extensions.objectFormat 2>/dev/null || true)"
if [[ -n "$object_format" ]]; then
  git init -q --object-format="$object_format" "$site"
else
  git init -q "$site"
fi
git -C "$site" remote add origin "https://x-access-token:${GITHUB_TOKEN}@github.com/${REPO}.git"
if fetch_out="$(git -C "$site" fetch -q origin gh-pages 2>&1)"; then
  git -C "$site" checkout -q -B gh-pages FETCH_HEAD
else
  echo "gh-pages 拉取失败（首次创建时正常），改用 orphan 分支: ${fetch_out}"
  git -C "$site" checkout -q --orphan gh-pages
fi

pages_url="https://$(printf '%s' "${REPO%%/*}" | tr '[:upper:]' '[:lower:]').github.io/${REPO##*/}"

# ---------- apt 源（reprepro） ----------
echo "==> updating apt repository (reprepro)"
apt_dir="$site/apt"
mkdir -p "$apt_dir/conf"
cat > "$apt_dir/conf/distributions" <<EOF
Origin: jump-rs
Label: jump-rs
Codename: stable
Architectures: amd64 arm64
Components: main
Description: jump-rs APT repository
SignWith: ${key_id}
EOF
for deb in "$DEBS_DIR"/*.deb; do
  [[ -e "$deb" ]] || continue
  # 直接加入 .deb（`reprepro include` 需要 .changes 文件；`includedeb` 直接接收 .deb）
  run_annotated "reprepro includedeb ($(basename "$deb"))" \
    reprepro --basedir "$apt_dir" includedeb stable "$deb"
done
cp "$work/REPO-GPG-KEY.asc" "$apt_dir/jump-rs.asc"

# ---------- dnf 源（createrepo_c + 签名 repomd.xml） ----------
echo "==> updating dnf repository (createrepo_c)"
rpm_dir="$site/rpm"
mkdir -p "$rpm_dir"
cp "$RPMS_DIR"/*.rpm "$rpm_dir/"
run_annotated "createrepo_c" createrepo_c --quiet --general-compress-type=gz "$rpm_dir"
run_annotated "gpg detach-sign repomd.xml" \
  gpg --batch --yes --armor --detach-sign --output "$rpm_dir/repodata/repomd.xml.asc" "$rpm_dir/repodata/repomd.xml"
cp "$work/REPO-GPG-KEY.asc" "$rpm_dir/RPM-GPG-KEY-jump-rs"
cat > "$rpm_dir/jump-rs.repo" <<EOF
[jump-rs]
name=jump-rs
baseurl=${pages_url}/rpm/
enabled=1
# 仅对仓库元数据（repomd.xml）签名校验；rpm 包本身未签名，完整性由已签名的元数据校验和保证
gpgcheck=0
repo_gpgcheck=1
gpgkey=${pages_url}/rpm/RPM-GPG-KEY-jump-rs
EOF

# ---------- MacPorts 自建 ports tree ----------
echo "==> updating MacPorts ports tree"
mkdir -p "$site/ports/sysutils/jump-rs"
cp "$PORTFILE" "$site/ports/sysutils/jump-rs/Portfile"

# ---------- 提交并推送 ----------
echo "==> committing and pushing gh-pages"
cd "$site"
git add -A
if git diff --cached --quiet; then
  echo "gh-pages 无变化"
  exit 0
fi
git -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit -q -m "release: ${TAG}"
run_annotated "git push gh-pages" git push -q origin HEAD:gh-pages
echo "gh-pages updated (apt/dnf/macports): ${pages_url}"
