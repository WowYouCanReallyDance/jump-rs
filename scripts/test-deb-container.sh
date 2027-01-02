#!/usr/bin/env bash
# 在 Debian/Ubuntu 容器中安装 .deb 并跑冒烟测试。
# 用法: scripts/test-deb-container.sh <deb> <image>
set -euo pipefail

deb="$(cd "$(dirname "${1:?usage: test-deb-container.sh <deb> <image>}")" && pwd)/$(basename "$1")"
image="${2:?usage: test-deb-container.sh <deb> <image>}"
repo_root="$(cd "$(dirname "$0")/.." && pwd)"

docker run --rm \
  -v "$repo_root/scripts:/scripts:ro" \
  -v "$deb:/tmp/pkg.deb:ro" \
  "$image" bash -c '
    set -euo pipefail
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq /tmp/pkg.deb
    bash /scripts/smoke-test.sh /usr/bin/jump-rs
  '

echo "deb test OK: $image"
