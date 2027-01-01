#!/usr/bin/env bash
# 构建本地 Docker 镜像并运行容器冒烟测试（rc 级要求）。
# 用法: scripts/test-docker-image.sh <docker_context_dir>
set -euo pipefail

ctx="$(cd "${1:?usage: test-docker-image.sh <docker_context_dir>}" && pwd)"
plat="linux/amd64"
case "$(uname -m)" in
  arm64 | aarch64) plat="linux/arm64" ;;
esac

docker build --platform "$plat" -t jump-rs:test "$ctx" >/dev/null
docker run --rm jump-rs:test --version
docker run --rm jump-rs:test --help >/dev/null

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/data" "$work/target"

docker run --rm \
  -v "$work/data:/data" -v "$work/target:/target" -e JUMP_HOME=/data \
  jump-rs:test -m ctest /target >/dev/null
out="$(docker run --rm \
  -v "$work/data:/data" -v "$work/target:/target" -e JUMP_HOME=/data \
  jump-rs:test --print ctest)"
if [[ "$out" != "/target" ]]; then
  echo "容器内跳转结果异常: $out" >&2
  exit 1
fi

echo "docker image test OK"
