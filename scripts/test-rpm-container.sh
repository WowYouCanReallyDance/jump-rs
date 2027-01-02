#!/usr/bin/env bash
# 在 RHEL/Fedora 容器中安装 .rpm 并跑冒烟测试；同时断言无动态库/脚本依赖（Requires 为空）。
# 用法: scripts/test-rpm-container.sh <rpm> <image>
set -euo pipefail

rpm_file="$(cd "$(dirname "${1:?usage: test-rpm-container.sh <rpm> <image>}")" && pwd)/$(basename "$1")"
image="${2:?usage: test-rpm-container.sh <rpm> <image>}"
repo_root="$(cd "$(dirname "$0")/.." && pwd)"

docker run --rm \
  -v "$repo_root/scripts:/scripts:ro" \
  -v "$rpm_file:/tmp/pkg.rpm:ro" \
  "$image" bash -c '
    set -euo pipefail
    reqs="$(rpm -qp --requires /tmp/pkg.rpm | grep -v "^rpmlib(" || true)"
    if [ -n "$reqs" ]; then
      echo "unexpected Requires:" >&2
      echo "$reqs" >&2
      exit 1
    fi
    dnf install -y -q /tmp/pkg.rpm
    bash /scripts/smoke-test.sh /usr/bin/jump-rs
  '

echo "rpm test OK: $image"
