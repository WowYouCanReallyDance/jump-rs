#!/usr/bin/env bash
# 推送 Homebrew formula 到 homebrew-jump-rs tap（仅正式版）。
# 需要环境变量: REPO, TAG, FORMULA, HOMEBREW_TAP_TOKEN
set -euo pipefail

: "${TAG:?}" "${FORMULA:?}" "${HOMEBREW_TAP_TOKEN:?}"
: "${REPO:=WowYouCanReallyDance/jump-rs}"

owner="${REPO%%/*}"
name="${REPO##*/}"
tap_repo="${owner}/homebrew-${name}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

git clone -q "https://x-access-token:${HOMEBREW_TAP_TOKEN}@github.com/${tap_repo}.git" "$work/tap"
mkdir -p "$work/tap/Formula"
cp "$FORMULA" "$work/tap/Formula/jump-rs.rb"

cd "$work/tap"
git add -A
if git diff --cached --quiet; then
  echo "homebrew tap 无变化"
  exit 0
fi
git -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit -q -m "jump-rs ${TAG}"
git push -q origin HEAD
echo "homebrew tap updated: ${tap_repo}"
