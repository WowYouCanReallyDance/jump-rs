#!/usr/bin/env bash
# 生成 winget manifest（WowYouCanReallyDance.JumpRs：version / installer / defaultLocale）。
# 用法: scripts/package-winget.sh <out_dir>
set -euo pipefail
source "$(dirname "$0")/common.sh"

out="${1:?usage: package-winget.sh <out_dir>}"
pkg_id="WowYouCanReallyDance.JumpRs"
# 使用 1.10.0 schema：兼容较旧的 winget CLI（1.12.0 schema 在旧版 winget 中会触发 schema header 警告）
schema="1.10.0"
dir="$out/manifests/w/WowYouCanReallyDance/JumpRs/${VERSION}"
mkdir -p "$dir"

win_amd="$(sha256_of "$(asset_name windows-amd64)")"
win_arm="$(sha256_of "$(asset_name windows-arm64)")"

cat > "$dir/${pkg_id}.yaml" <<EOF
# yaml-language-server: \$schema=https://aka.ms/winget-manifest.version.${schema}.schema.json
PackageIdentifier: ${pkg_id}
PackageVersion: ${VERSION}
DefaultLocale: en-US
ManifestType: version
ManifestVersion: ${schema}
EOF

cat > "$dir/${pkg_id}.installer.yaml" <<EOF
# yaml-language-server: \$schema=https://aka.ms/winget-manifest.installer.${schema}.schema.json
PackageIdentifier: ${pkg_id}
PackageVersion: ${VERSION}
InstallerType: zip
NestedInstallerType: portable
NestedInstallerFiles:
- RelativeFilePath: jump-rs.exe
  PortableCommandAlias: jump-rs
Installers:
- Architecture: x64
  InstallerUrl: ${RELEASE_URL}/$(asset_name windows-amd64)
  InstallerSha256: ${win_amd}
- Architecture: arm64
  InstallerUrl: ${RELEASE_URL}/$(asset_name windows-arm64)
  InstallerSha256: ${win_arm}
ManifestType: installer
ManifestVersion: ${schema}
EOF

cat > "$dir/${pkg_id}.locale.en-US.yaml" <<EOF
# yaml-language-server: \$schema=https://aka.ms/winget-manifest.defaultLocale.${schema}.schema.json
PackageIdentifier: ${pkg_id}
PackageVersion: ${VERSION}
PackageLocale: en-US
Publisher: WowYouCanReallyDance
PublisherUrl: https://github.com/WowYouCanReallyDance
PackageName: jump-rs
PackageUrl: https://github.com/${REPO}
License: MIT OR Apache-2.0
LicenseUrl: https://github.com/${REPO}/blob/main/LICENSE-MIT
ShortDescription: Jump to a directory using your mnemonic tag
Description: jump-rs marks directories with mnemonic tags and jumps to them via shell integration (jump-rs / jp wrapper functions).
Moniker: jump-rs
Tags:
- cli
- directory
- jump
- cd
- shell
ManifestType: defaultLocale
ManifestVersion: ${schema}
EOF

echo "winget manifests -> $dir"
