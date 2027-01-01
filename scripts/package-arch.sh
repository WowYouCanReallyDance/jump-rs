#!/usr/bin/env bash
# 生成 AUR 用的 PKGBUILD（jump-rs-bin，指向本 Release 的 linux-amd64 / linux-arm64 归档）。
# .SRCINFO 由 CI 在 Arch 容器中用 `makepkg --printsrcinfo` 生成，保证与 PKGBUILD 一致。
# 用法: scripts/package-arch.sh <out_dir>
set -euo pipefail
source "$(dirname "$0")/common.sh"

out="${1:?usage: package-arch.sh <out_dir>}"
mkdir -p "$out"

sha_x86="$(sha256_of "$(asset_name linux-amd64)")"
sha_arm="$(sha256_of "$(asset_name linux-arm64)")"
src_x86="${RELEASE_URL}/$(asset_name linux-amd64)"
src_arm="${RELEASE_URL}/$(asset_name linux-arm64)"
# Arch 的 pkgver 不允许包含连字符（预发布后缀 0.1.4-rc -> 0.1.4.rc）
pkgver="${VERSION//-/.}"

cat > "$out/PKGBUILD" <<EOF
# Maintainer: WowYouCanReallyDance <58836792+WowYouCanReallyDance@users.noreply.github.com>
pkgname=jump-rs-bin
pkgver=${pkgver}
pkgrel=1
pkgdesc="Jump to a directory using your mnemonic tag (prebuilt binary)"
arch=('x86_64' 'aarch64')
url="https://github.com/${REPO}"
license=('MIT' 'Apache-2.0')
provides=('jump-rs')
conflicts=('jump-rs')
options=('!strip' '!debug')
source_x86_64=("${src_x86}")
source_aarch64=("${src_arm}")
sha256sums_x86_64=('${sha_x86}')
sha256sums_aarch64=('${sha_arm}')

package() {
  install -Dm755 "\${srcdir}/jump-rs" "\${pkgdir}/usr/bin/jump-rs"
}
EOF

echo "PKGBUILD -> $out/PKGBUILD"
