#!/usr/bin/env bash
# 在 Arch 容器中验证 PKGBUILD / .SRCINFO 并构建安装 jump-rs-bin，再跑冒烟测试。
# 用法: scripts/test-arch-container.sh <arch_dir（含 PKGBUILD 与 .SRCINFO）>
set -euo pipefail

arch_dir="$(cd "${1:?usage: test-arch-container.sh <arch_dir>}" && pwd)"
repo_root="$(cd "$(dirname "$0")/.." && pwd)"

docker run --rm \
  -v "$arch_dir:/pkg:ro" \
  -v "$repo_root/scripts:/scripts:ro" \
  archlinux:base-devel bash -c '
    set -euo pipefail
    pacman -Sy --noconfirm --needed curl shadow >/dev/null
    useradd -m builder
    cp -r /pkg /home/builder/pkg
    chown -R builder:builder /home/builder/pkg
    runuser -u builder -- env HOME=/home/builder bash -c "cd /home/builder/pkg && makepkg --printsrcinfo" > /tmp/SRCINFO.expected
    diff -u /pkg/.SRCINFO /tmp/SRCINFO.expected
    runuser -u builder -- env HOME=/home/builder bash -c "cd /home/builder/pkg && makepkg --noconfirm"
    pacman -U --noconfirm /home/builder/pkg/jump-rs-bin-*.pkg.tar.* >/dev/null
    bash /scripts/smoke-test.sh /usr/bin/jump-rs
  '

echo "arch package test OK"
