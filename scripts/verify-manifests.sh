#!/usr/bin/env bash
# 校验生成的 scoop / winget / homebrew 清单：结构可解析、URL 与 sha256 与 Release 资产一致。
# 用法: scripts/verify-manifests.sh <dist_dir> <homebrew_dir> <scoop_dir> <winget_dir>
set -euo pipefail
source "$(dirname "$0")/common.sh"

DIST_DIR="${1:?usage: verify-manifests.sh <dist_dir> <homebrew_dir> <scoop_dir> <winget_dir>}"
homebrew_dir="${2:?}"
scoop_dir="${3:?}"
winget_dir="${4:?}"
export DIST_DIR homebrew_dir scoop_dir winget_dir REPO TAG VERSION

python3 - <<'PY'
import json
import os
import re
import sys

repo = os.environ["REPO"]
tag = os.environ["TAG"]
version = os.environ["VERSION"]
dist = os.environ["DIST_DIR"]
release_url = f"https://github.com/{repo}/releases/download/{tag}"

sums = {}
with open(os.path.join(dist, "SHA256SUMS"), encoding="utf-8") as fh:
    for line in fh:
        parts = line.split()
        if len(parts) >= 2:
            sums[parts[1].lstrip("*")] = parts[0]

def asset(os_arch):
    ext = ".zip" if os_arch.startswith("windows-") else ".tar.gz"
    return f"jump-rs-{tag}-{os_arch}{ext}"

errors = []

def check(cond, msg):
    if not cond:
        errors.append(msg)

# ---------- scoop ----------
with open(os.path.join(os.environ["scoop_dir"], "bucket", "jump-rs.json"), encoding="utf-8") as fh:
    scoop = json.load(fh)
check(scoop.get("version") == version, f"scoop version 不一致: {scoop.get('version')}")
check(scoop.get("bin") == "jump-rs.exe", "scoop bin 应为 jump-rs.exe（jp 不随包分发）")
for key, os_arch in (("64bit", "windows-amd64"), ("arm64", "windows-arm64")):
    entry = scoop.get("architecture", {}).get(key, {})
    name = asset(os_arch)
    check(entry.get("url") == f"{release_url}/{name}", f"scoop {key} url 不一致")
    check(entry.get("hash") == sums.get(name), f"scoop {key} hash 与 SHA256SUMS 不一致")

# ---------- homebrew ----------
formula = open(os.path.join(os.environ["homebrew_dir"], "Formula", "jump-rs.rb"), encoding="utf-8").read()
check(f'version "{version}"' in formula, "homebrew version 不一致")
check('license any_of: ["MIT", "Apache-2.0"]' in formula, "homebrew license 不一致")
for os_arch in ("macos-arm64", "macos-amd64", "linux-arm64", "linux-amd64"):
    name = asset(os_arch)
    check(f"{release_url}/{name}" in formula, f"homebrew 缺少 {os_arch} url")
    check(f'sha256 "{sums.get(name)}"' in formula, f"homebrew {os_arch} sha256 不一致")

# ---------- winget ----------
pkg_id = "WowYouCanReallyDance.JumpRs"
wdir = os.path.join(os.environ["winget_dir"], "manifests", "w", "WowYouCanReallyDance", "JumpRs", version)
for fname in (
    f"{pkg_id}.yaml",
    f"{pkg_id}.installer.yaml",
    f"{pkg_id}.locale.en-US.yaml",
):
    path = os.path.join(wdir, fname)
    check(os.path.isfile(path), f"winget 缺少 {fname}")
if not errors:
    ver = open(os.path.join(wdir, f"{pkg_id}.yaml"), encoding="utf-8").read()
    check(f"PackageVersion: {version}" in ver, "winget version 不一致")
    inst = open(os.path.join(wdir, f"{pkg_id}.installer.yaml"), encoding="utf-8").read()
    check("InstallerType: zip" in inst, "winget InstallerType 应为 zip")
    check("NestedInstallerType: portable" in inst, "winget NestedInstallerType 应为 portable")
    check("RelativeFilePath: jump-rs.exe" in inst, "winget 相对路径应为 jump-rs.exe")
    check("PortableCommandAlias: jump-rs" in inst, "winget PortableCommandAlias 应为 jump-rs")
    for os_arch, arch in (("windows-amd64", "x64"), ("windows-arm64", "arm64")):
        name = asset(os_arch)
        check(f"Architecture: {arch}" in inst, f"winget 缺少架构 {arch}")
        check(f"InstallerUrl: {release_url}/{name}" in inst, f"winget {arch} url 不一致")
        check(f"InstallerSha256: {sums.get(name)}" in inst, f"winget {arch} sha256 不一致")
    locale = open(os.path.join(wdir, f"{pkg_id}.locale.en-US.yaml"), encoding="utf-8").read()
    check(f"PackageIdentifier: {pkg_id}" in locale, "winget locale PackageIdentifier 不一致")
    check("ManifestVersion: 1.12.0" in locale, "winget ManifestVersion 不一致")

if errors:
    for err in errors:
        print(f"::error::{err}", file=sys.stderr)
    sys.exit(1)

print("verify-manifests OK")
PY
