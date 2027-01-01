#!/usr/bin/env bash
# 生成 Homebrew formula（四平台 url + sha256）。
# 用法: scripts/package-homebrew.sh <out_dir>
set -euo pipefail
source "$(dirname "$0")/common.sh"

out="${1:?usage: package-homebrew.sh <out_dir>}"
mkdir -p "$out/Formula"

mac_arm="$(sha256_of "$(asset_name macos-arm64)")"
mac_amd="$(sha256_of "$(asset_name macos-amd64)")"
lin_arm="$(sha256_of "$(asset_name linux-arm64)")"
lin_amd="$(sha256_of "$(asset_name linux-amd64)")"

cat > "$out/Formula/jump-rs.rb" <<EOF
class JumpRs < Formula
  desc "Jump to a directory using your mnemonic tag"
  homepage "https://github.com/${REPO}"
  version "${VERSION}"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    if Hardware::CPU.arm?
      url "${RELEASE_URL}/$(asset_name macos-arm64)"
      sha256 "${mac_arm}"
    else
      url "${RELEASE_URL}/$(asset_name macos-amd64)"
      sha256 "${mac_amd}"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "${RELEASE_URL}/$(asset_name linux-arm64)"
      sha256 "${lin_arm}"
    else
      url "${RELEASE_URL}/$(asset_name linux-amd64)"
      sha256 "${lin_amd}"
    end
  end

  def install
    bin.install "jump-rs"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/jump-rs --version")
  end
end
EOF

echo "homebrew formula -> $out/Formula/jump-rs.rb"
