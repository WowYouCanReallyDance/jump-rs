#!/usr/bin/env bash
# 向 microsoft/winget-pkgs 提交 PR（fork + REST API，避免克隆超大仓库；仅正式版）。
# 需要环境变量: REPO, TAG, VERSION, MANIFEST_DIR, WINGET_TOKEN
set -euo pipefail

: "${TAG:?}" "${VERSION:?}" "${MANIFEST_DIR:?}" "${WINGET_TOKEN:?}"
: "${REPO:=WowYouCanReallyDance/jump-rs}"

owner="${REPO%%/*}"
export GH_TOKEN="$WINGET_TOKEN"
branch="jump-rs-${TAG}"

# 1. 确保 fork 存在（已存在时 POST 返回现有 fork）
gh api --method POST "repos/microsoft/winget-pkgs/forks" >/dev/null 2>&1 || true
fork_ok=false
for _ in $(seq 1 30); do
  if gh api "repos/${owner}/winget-pkgs" >/dev/null 2>&1; then
    fork_ok=true
    break
  fi
  sleep 5
done
if [[ "$fork_ok" != true ]]; then
  echo "::error::winget fork (${owner}/winget-pkgs) 不可用，请检查 WINGET_TOKEN 权限" >&2
  exit 1
fi

# 2. 基于 fork 的 master 创建分支（重跑时先删除旧分支）
base_sha=""
for _ in $(seq 1 12); do
  if base_sha="$(gh api "repos/${owner}/winget-pkgs/git/ref/heads/master" --jq '.object.sha' 2>/dev/null)"; then
    break
  fi
  sleep 5
done
if [[ -z "$base_sha" ]]; then
  echo "::error::无法获取 ${owner}/winget-pkgs 的 master 分支" >&2
  exit 1
fi
if gh api "repos/${owner}/winget-pkgs/git/ref/heads/${branch}" >/dev/null 2>&1; then
  gh api --method DELETE "repos/${owner}/winget-pkgs/git/refs/heads/${branch}" >/dev/null
fi
gh api --method POST "repos/${owner}/winget-pkgs/git/refs" \
  -f ref="refs/heads/${branch}" -f sha="$base_sha" >/dev/null

# 3. 上传 manifest 文件（contents API）
while IFS= read -r -d '' file; do
  rel="${file#"$MANIFEST_DIR"/}"
  content="$(base64 < "$file" | tr -d '\n')"
  gh api --method PUT "repos/${owner}/winget-pkgs/contents/${rel}" \
    -f message="Add WowYouCanReallyDance.JumpRs ${VERSION}" \
    -f content="$content" \
    -f branch="$branch" >/dev/null
done < <(find "$MANIFEST_DIR" -type f -print0)

# 4. 创建 PR（首次为新包，后续为版本更新）
pkg_dir="manifests/w/WowYouCanReallyDance/JumpRs"
if gh api "repos/microsoft/winget-pkgs/contents/${pkg_dir}" >/dev/null 2>&1; then
  title="Update: WowYouCanReallyDance.JumpRs version ${VERSION}"
else
  title="New package: WowYouCanReallyDance.JumpRs version ${VERSION}"
fi

pr_url="$(gh api --method POST "repos/microsoft/winget-pkgs/pulls" \
  -f title="$title" \
  -f head="${owner}:${branch}" \
  -f base="master" \
  -f body="Automated submission for jump-rs ${VERSION} (${TAG})." \
  --jq '.html_url')"

echo "winget PR: $pr_url"
