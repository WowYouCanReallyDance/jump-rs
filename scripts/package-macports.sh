#!/usr/bin/env bash
# 生成 MacPorts binary Portfile（distfiles 指向本 Release 的 macos-amd64 / macos-arm64 归档）。
# 用法: scripts/package-macports.sh <out_dir>
set -euo pipefail
source "$(dirname "$0")/common.sh"

out="${1:?usage: package-macports.sh <out_dir>}"
mkdir -p "$out"

arm_file="$(asset_name macos-arm64)"
amd_file="$(asset_name macos-amd64)"
arm_sha="$(sha256_of "$arm_file")"
amd_sha="$(sha256_of "$amd_file")"

cat > "$out/Portfile" <<EOF
# -*- coding: utf-8; mode: tcl; tab-width: 4; indent-tabs-mode: nil; c-basic-offset: 4 -*- vim:fenc=utf-8:ft=tcl:et:sw=4:ts=4:sts=4

PortSystem          1.0

name                jump-rs
version             ${VERSION}
categories          sysutils
maintainers         {users.noreply.github.com:58836792+WowYouCanReallyDance @WowYouCanReallyDance} openmaintainer
description         Jump to a directory using your mnemonic tag
long_description    jump-rs marks directories with mnemonic tags and jumps to them via shell integration (jump-rs / jp wrapper functions).
homepage            https://github.com/${REPO}
license             MIT OR Apache-2.0
supported_archs     arm64 x86_64

if {\${configure.build_arch} eq "arm64"} {
    distfiles       ${RELEASE_URL}/${arm_file}
    checksums       sha256 ${arm_sha}
} else {
    distfiles       ${RELEASE_URL}/${amd_file}
    checksums       sha256 ${amd_sha}
}

use_configure       no
build {}

destroot {
    xinstall -m 0755 \${worksrcpath}/jump-rs \${destroot}\${prefix}/bin/jump-rs
}
EOF

echo "Portfile -> $out/Portfile"
