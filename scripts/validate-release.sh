#!/usr/bin/env bash
# 校验 Release tag：格式、版本号与 Cargo.toml 一致、分支归属（发布规约入口校验）。
# 用法: scripts/validate-release.sh <tag>
# 要求：在仓库根目录执行，且已 fetch origin 的 dev/main 分支与 tag。
set -euo pipefail

tag="${1:?usage: validate-release.sh <tag>}"
version="${tag#v}"

die() {
  echo "::error::$*" >&2
  exit 1
}

# 1. tag 格式：vX.Y.Z 或 vX.Y.Z-{dev|alpha|beta|rc}（预发布后缀不编号）
if [[ ! "$version" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)(-(dev|alpha|beta|rc))?$ ]]; then
  die "非法 tag 格式: $tag（要求 vX.Y.Z 或 vX.Y.Z-{dev|alpha|beta|rc}）"
fi
channel="${BASH_REMATCH[5]:-stable}"

# 2. tag 版本必须与 Cargo.toml 的 package.version 完全一致（含预发布后缀）
cargo_version="$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"])')"
if [[ "$cargo_version" != "$version" ]]; then
  die "tag 版本 ($version) 与 Cargo.toml package.version ($cargo_version) 不一致"
fi

# 3. 分支归属
tag_commit="$(git rev-parse --verify "${tag}^{commit}" 2>/dev/null || git rev-parse HEAD)"
if [[ "$channel" == "stable" ]]; then
  # 正式 tag：必须位于 main 上，且是来自 dev 的 merge commit（--no-ff）
  if ! git merge-base --is-ancestor "$tag_commit" origin/main; then
    die "正式 tag $tag 必须位于 main 分支历史中"
  fi
  read -r -a rev_parents <<< "$(git rev-list --parents -n 1 "$tag_commit")"
  if [[ ${#rev_parents[@]} -ne 3 ]]; then
    die "正式 tag $tag 必须打在 dev → main 的 merge commit 上（当前提交不是双亲 merge commit）"
  fi
  merged_from_dev=false
  for parent in "${rev_parents[@]:1}"; do
    if git merge-base --is-ancestor "$parent" origin/dev; then
      merged_from_dev=true
    fi
  done
  if [[ "$merged_from_dev" != true ]]; then
    die "正式 tag $tag 的 merge commit 必须包含来自 dev 的合并（父提交不在 dev 历史中）"
  fi
else
  # 预发布 tag：必须位于 dev 历史中，仅允许 dev 来源
  if ! git merge-base --is-ancestor "$tag_commit" origin/dev; then
    die "预发布 tag $tag 必须位于 dev 分支历史中"
  fi
fi

# 4. 输出通道信息
prerelease=false
profile=prod
if [[ "$channel" != "stable" ]]; then
  prerelease=true
  profile=dev
fi

{
  echo "version=$version"
  echo "channel=$channel"
  echo "prerelease=$prerelease"
  echo "profile=$profile"
} | tee -a "${GITHUB_OUTPUT:-/dev/null}"
