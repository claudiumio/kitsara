#!/usr/bin/env bash
# Builds the Debian/Ubuntu package: scripts/package_deb.sh [OUTPUT_DIR]
#
# wgpu-native is not in the Debian archive, so the copy that scripts/install_wgpu.sh installs is
# checked by hash and shipped in /usr/lib/kitsara next to the binary. The package needs at least the glibc of the build machine.
set -euo pipefail

WGPU_TAG=v29.0.0.0
WGPU_LIB=/usr/local/lib/libwgpu_native.so
WGPU_LIB_SHA256=9637b9dca87f44e7df5fae922c8173a4c9456d508caaebc0b8e2c7fe327918e8

cd "$(dirname "$0")/.."
mkdir -p "${1:-dist}"
out=$(cd "${1:-dist}" && pwd)

arch=$(dpkg --print-architecture)
if [ "$arch" != amd64 ]; then
  echo "package_deb: only amd64 has a pinned wgpu-native, not $arch" >&2
  exit 1
fi
for tool in blood patchelf strip dpkg-shlibdeps dpkg-deb; do
  command -v "$tool" >/dev/null || { echo "package_deb: missing $tool" >&2; exit 1; }
done
echo "$WGPU_LIB_SHA256  $WGPU_LIB" | sha256sum -c --status 2>/dev/null || {
  echo "package_deb: $WGPU_LIB is missing or not $WGPU_TAG; run scripts/install_wgpu.sh as root" >&2
  exit 1
}
version=$(sed -n 's/^ *version: "\(.*\)"$/\1/p' package.blood)
toolchain=$(dirname "$(readlink -f "$(command -v blood)")")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

root=$work/root
app=$root/usr/lib/kitsara
doc=$root/usr/share/doc/kitsara
install -d "$app" "$doc" "$root/usr/bin" "$root/DEBIAN"

export BLOOD_CC="${BLOOD_CC:-$PWD/scripts/blood-cc.sh}"
blood pkg fetch
# A fresh store, because cached objects may have been compiled without the headers.
blood build kitsara.main --release --db "$work/store" -o "$app/kitsara"
# The ui package drops whatever has no headers, so a missing one would yield an app with no window.
needed=$(patchelf --print-needed "$app/kitsara")
for lib in libwgpu_native.so libxcb.so.1 libwayland-client.so.0 libxkbcommon.so.0 libharfbuzz.so.0 \
           libfontconfig.so.1 libfreetype.so.6; do
  grep -qx "$lib" <<<"$needed" || { echo "package_deb: built without $lib; install its -dev package" >&2; exit 1; }
done

install -m 644 "$WGPU_LIB" "$app/"
strip --strip-unneeded "$app/kitsara" "$app/libwgpu_native.so"
patchelf --set-rpath /usr/lib/kitsara "$app/kitsara"
ln -s ../lib/kitsara/kitsara "$root/usr/bin/kitsara"
install -Dm 644 packaging/linux/kitsara.desktop "$root/usr/share/applications/kitsara.desktop"
install -Dm 644 packaging/linux/kitsara.png "$root/usr/share/icons/hicolor/256x256/apps/kitsara.png"
{
  printf 'Kitsara\nhttps://github.com/claudiumio/kitsara\n\n'
  cat ../LICENSE
  printf '\n\n==== libwgpu_native.so (wgpu-native %s, MIT or Apache-2.0) ====\n\n' "$WGPU_TAG"
  cat packaging/linux/wgpu-native-LICENSE.MIT
  printf '\n\n==== Blood runtime, standard library and ui ====\n\n'
  cat "$toolchain/LICENSE" "$toolchain/UNICODE-LICENSE.txt" "$toolchain/THIRD-PARTY-NOTICES.md"
} >"$doc/copyright"
chmod 644 "$doc/copyright"

mkdir "$work/debian"
printf 'Source: kitsara\n\nPackage: kitsara\nArchitecture: %s\n' "$arch" >"$work/debian/control"
depends=$(cd "$work" && dpkg-shlibdeps -O -lroot/usr/lib/kitsara -xkitsara \
  root/usr/lib/kitsara/kitsara root/usr/lib/kitsara/libwgpu_native.so | sed -n 's/^shlibs:Depends=//p')
[ -n "$depends" ]

# Opened at run time, so dpkg-shlibdeps cannot see them: libvulkan1 and libdbus-1-3.
cat >"$root/DEBIAN/control" <<CONTROL
Package: kitsara
Version: $version
Architecture: $arch
Maintainer: claudiumio <claudiumio@users.noreply.github.com>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: $depends, libdbus-1-3, libvulkan1
Recommends: mesa-vulkan-drivers | vulkan-driver, curl, libnotify-bin, xdg-utils
Section: utils
Priority: optional
Homepage: https://github.com/claudiumio/kitsara
Description: machine temperature monitor for the system tray
 Shows CPU and GPU temperature, usage, power, fans, battery and memory, with
 per-core history, a sensor list and a tray icon that follows the heat.
 It only reads sensors: it never changes frequency, voltage or fans.
CONTROL

deb=$out/kitsara_${version}_$arch.deb
SOURCE_DATE_EPOCH=$(git log -1 --format=%ct) dpkg-deb --root-owner-group --build "$root" "$deb"
