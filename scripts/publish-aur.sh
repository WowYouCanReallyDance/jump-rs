#!/usr/bin/env bash
# 通过 SSH 推送更新 AUR 的 jump-rs-bin（仅正式版）。
# 需要环境变量: TAG, PKGBUILD_DIR（含 PKGBUILD 与 .SRCINFO）, AUR_SSH_KEY
set -euo pipefail

: "${TAG:?}" "${PKGBUILD_DIR:?}" "${AUR_SSH_KEY:?}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/ssh"
chmod 700 "$work/ssh"
printf '%s\n' "$AUR_SSH_KEY" > "$work/ssh/id_ed25519"
chmod 600 "$work/ssh/id_ed25519"
ssh-keyscan -t ed25519,rsa aur.archlinux.org > "$work/ssh/known_hosts" 2>/dev/null || true

export GIT_SSH_COMMAND="ssh -i $work/ssh/id_ed25519 -o IdentitiesOnly=yes -o UserKnownHostsFile=$work/ssh/known_hosts -o StrictHostKeyChecking=yes"

aur_url="ssh://aur@aur.archlinux.org/jump-rs-bin.git"
if ! git clone -q "$aur_url" "$work/aur" 2>/dev/null; then
  # 首次发布：AUR 仓库尚未创建，本地初始化后首次 push 会自动创建
  mkdir -p "$work/aur"
  git -C "$work/aur" init -q
  git -C "$work/aur" remote add origin "$aur_url"
fi

cp "$PKGBUILD_DIR/PKGBUILD" "$PKGBUILD_DIR/.SRCINFO" "$work/aur/"
cd "$work/aur"
git add PKGBUILD .SRCINFO
if git diff --cached --quiet; then
  echo "AUR 无变化"
  exit 0
fi
git -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit -q -m "jump-rs-bin ${TAG}"
git push -q origin HEAD:master
echo "AUR updated: jump-rs-bin"
