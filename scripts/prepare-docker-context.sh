#!/usr/bin/env bash
# 准备 docker build 上下文：Dockerfile + 从 Release 归档解压出的两个 linux 静态二进制。
# 用法: scripts/prepare-docker-context.sh <dist_dir> <out_dir>
set -euo pipefail

dist="${1:?usage: prepare-docker-context.sh <dist_dir> <out_dir>}"
out="${2:?}"
repo_root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$out"
cp "$repo_root/Dockerfile" "$out/Dockerfile"

for arch in amd64 arm64; do
  archive="$(ls "$dist"/jump-rs-v*-linux-"$arch".tar.gz)"
  tmp="$(mktemp -d)"
  tar -xzf "$archive" -C "$tmp"
  cp "$tmp/jump-rs" "$out/jump-rs-linux-$arch"
  chmod 755 "$out/jump-rs-linux-$arch"
  rm -rf "$tmp"
done

echo "docker context -> $out"
