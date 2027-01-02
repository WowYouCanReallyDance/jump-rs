#!/usr/bin/env bash
# 生成 Scoop bucket manifest（64bit + arm64）。
# 用法: scripts/package-scoop.sh <out_dir>
set -euo pipefail
source "$(dirname "$0")/common.sh"

out="${1:?usage: package-scoop.sh <out_dir>}"
mkdir -p "$out/bucket"

win_amd="$(sha256_of "$(asset_name windows-amd64)")"
win_arm="$(sha256_of "$(asset_name windows-arm64)")"

cat > "$out/bucket/jump-rs.json" <<EOF
{
  "version": "${VERSION}",
  "description": "Jump to a directory using your mnemonic tag",
  "homepage": "https://github.com/${REPO}",
  "license": "MIT OR Apache-2.0",
  "architecture": {
    "64bit": {
      "url": "${RELEASE_URL}/$(asset_name windows-amd64)",
      "hash": "${win_amd}"
    },
    "arm64": {
      "url": "${RELEASE_URL}/$(asset_name windows-arm64)",
      "hash": "${win_arm}"
    }
  },
  "bin": "jump-rs.exe",
  "checkver": {
    "github": "https://github.com/${REPO}"
  },
  "autoupdate": {
    "architecture": {
      "64bit": {
        "url": "https://github.com/${REPO}/releases/download/v\$version/jump-rs-v\$version-windows-amd64.zip"
      },
      "arm64": {
        "url": "https://github.com/${REPO}/releases/download/v\$version/jump-rs-v\$version-windows-arm64.zip"
      }
    }
  }
}
EOF

echo "scoop manifest -> $out/bucket/jump-rs.json"
