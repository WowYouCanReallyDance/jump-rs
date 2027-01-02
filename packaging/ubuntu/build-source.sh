#!/usr/bin/env bash
# 在 Debian/Ubuntu 上构建 jump-rs 的 Launchpad PPA 源码包（打包 GitHub Release 的静态二进制）。
#
# 依赖（Ubuntu/Debian）:
#   sudo apt-get install -y devscripts dput debhelper dpkg-dev curl gnupg
#
# 用法:
#   GPG_KEY_ID=<GPG key ID 或指纹> [DISTRIBUTION=noble] [UPLOAD=ppa:<用户名>/jump-rs] \
#     packaging/ubuntu/build-source.sh
#
# 环境变量:
#   GPG_KEY_ID    用于签名 .dsc / .changes 的 GPG key（必需，且需已注册到 Launchpad）
#   DISTRIBUTION  changelog 中的 Ubuntu 系列（默认 noble，即 24.04 LTS）
#   UPLOAD        若设置则构建后自动 dput 到该 PPA（如 ppa:user/jump-rs）
#   OUTPUT_DIR    源码包输出目录（默认 <repo>/ppa-out）
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
version="${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$repo_root/Cargo.toml" | head -n1)}"
tag="v${version}"
repo="WowYouCanReallyDance/jump-rs"
base_url="https://github.com/${repo}/releases/download/${tag}"
distribution="${DISTRIBUTION:-noble}"
out_dir="${OUTPUT_DIR:-$repo_root/ppa-out}"
: "${GPG_KEY_ID:?请设置 GPG_KEY_ID（用于签名源码包的 GPG key ID 或指纹）}"

work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
src="${work}/jump-rs-${version}"
mkdir -p "$src/bin/amd64" "$src/bin/arm64"

echo "==> 下载 v${version} 预编译二进制"
for pair in "linux-amd64:amd64" "linux-arm64:arm64"; do
  os_arch="${pair%%:*}"
  deb_arch="${pair##*:}"
  url="${base_url}/jump-rs-${tag}-${os_arch}.tar.gz"
  curl -fsSL "$url" -o "${work}/${os_arch}.tar.gz"
  tar -xzf "${work}/${os_arch}.tar.gz" -C "${work}"
  mv "${work}/jump-rs" "${src}/bin/${deb_arch}/jump-rs"
done
cp "$repo_root/LICENSE-MIT" "$repo_root/LICENSE-APACHE" "$repo_root/README.md" "$src/"
cp -r "$repo_root/packaging/debian" "$src/debian"

cat > "$src/debian/changelog" <<EOF
jump-rs (${version}-1) ${distribution}; urgency=medium

  * Release ${version}.

 -- WowYouCanReallyDance <58836792+WowYouCanReallyDance@users.noreply.github.com>  $(date -R)
EOF

echo "==> 构建并签名源码包（GPG key: ${GPG_KEY_ID}）"
(cd "$src" && dpkg-buildpackage -S -sa -k"${GPG_KEY_ID}")

mkdir -p "$out_dir"
cp "$work"/jump-rs_* "$out_dir"/
changes="${out_dir}/jump-rs_${version}-1_source.changes"
ls -l "$out_dir"/jump-rs_*

if [ -n "${UPLOAD:-}" ]; then
  echo "==> 上传到 ${UPLOAD}"
  dput "$UPLOAD" "$changes"
else
  echo "==> 源码包已生成: ${changes}"
  echo "    上传命令: dput ppa:<你的 Launchpad 用户名>/jump-rs ${changes}"
fi
