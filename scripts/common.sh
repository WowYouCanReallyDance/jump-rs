#!/usr/bin/env bash
# 打包/发布脚本公共变量与函数（由其他脚本 source）。

: "${REPO:=WowYouCanReallyDance/jump-rs}"
: "${TAG:?TAG is required (e.g. v0.1.0)}"
: "${VERSION:=${TAG#v}}"
RELEASE_URL="https://github.com/${REPO}/releases/download/${TAG}"

# 归档文件名：jump-rs-v{version}-{os-arch}.{tar.gz|zip}
asset_name() {
  local os_arch="$1" ext=".tar.gz"
  case "$os_arch" in
    windows-*) ext=".zip" ;;
  esac
  printf 'jump-rs-%s-%s%s\n' "$TAG" "$os_arch" "$ext"
}

# 从 $DIST_DIR/SHA256SUMS 中取某个归档的 sha256
sha256_of() {
  local file="$1"
  : "${DIST_DIR:?DIST_DIR is required}"
  local sum
  sum="$(awk -v f="$file" '{ p = $2; sub(/^\*/, "", p); if (p == f) { print $1; exit } }' "$DIST_DIR/SHA256SUMS")"
  if [[ -z "$sum" ]]; then
    echo "::error::SHA256SUMS 中未找到 $file" >&2
    exit 1
  fi
  printf '%s\n' "$sum"
}
