#!/usr/bin/env bash
# Installs the pinned wgpu-native in /usr/local, where the ui package looks for it. Run as root.
set -euo pipefail

tag=v29.0.0.0
sha256=cf614af80f23c6364a13f6569e7ae4ca7367ebf6062e3d3d6e80e205264636b4

[ "$(uname -m)" = x86_64 ] || { echo "install_wgpu: only x86_64 is pinned" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl -fsSL -o "$work/wgpu.zip" \
  "https://github.com/gfx-rs/wgpu-native/releases/download/$tag/wgpu-linux-x86_64-release.zip"
echo "$sha256  $work/wgpu.zip" | sha256sum -c - >/dev/null
unzip -q "$work/wgpu.zip" -d "$work"
install -Dm 644 -t /usr/local/include/webgpu "$work"/include/webgpu/*.h
install -Dm 644 -t /usr/local/lib "$work/lib/libwgpu_native.so"
ldconfig
echo "wgpu-native $tag installed in /usr/local"
