#!/usr/bin/env bash
# 推送 Scoop manifest 到 scoop-jump-rs bucket 仓库（仅正式版）。
# 需要环境变量: REPO, TAG, MANIFEST, SCOOP_TOKEN
set -euo pipefail

: "${TAG:?}" "${MANIFEST:?}" "${SCOOP_TOKEN:?}"
: "${REPO:=WowYouCanReallyDance/jump-rs}"

owner="${REPO%%/*}"
name="${REPO##*/}"
bucket_repo="${owner}/scoop-${name}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

git clone -q "https://x-access-token:${SCOOP_TOKEN}@github.com/${bucket_repo}.git" "$work/bucket"
mkdir -p "$work/bucket/bucket"
cp "$MANIFEST" "$work/bucket/bucket/jump-rs.json"

cd "$work/bucket"
git add -A
if git diff --cached --quiet; then
  echo "scoop bucket 无变化"
  exit 0
fi
git -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit -q -m "jump-rs ${TAG}"
git push -q origin HEAD
echo "scoop bucket updated: ${bucket_repo}"
