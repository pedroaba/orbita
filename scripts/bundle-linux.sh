#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
architecture=$(dpkg --print-architecture)
binary="${1:-target/release/orbita}"
output="$PWD/target/packages"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/DEBIAN" "$output"
install -Dm755 "$binary" "$stage/usr/bin/orbita"
install -Dm644 assets/brand/orbita.png "$stage/usr/share/icons/hicolor/512x512/apps/orbita.png"
install -Dm644 packaging/orbita.desktop "$stage/usr/share/applications/orbita.desktop"
install -Dm644 LICENSE "$stage/usr/share/doc/orbita/copyright"

# Resolve native shared-library requirements from the actual built binary.
mkdir -p "$stage/debian"
printf "Source: orbita\n\nPackage: orbita\nArchitecture: any\n" > "$stage/debian/control"
dependencies=$(cd "$stage" && dpkg-shlibdeps -O -eusr/bin/orbita | sed -n 's/^shlibs:Depends=//p')
rm -rf "$stage/debian"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: orbita
Version: $version
Architecture: $architecture
Maintainer: Pedro Abade <pedroaba@users.noreply.github.com>
Depends: $dependencies
Recommends: xdg-desktop-portal, libgl1-mesa-dri, mesa-vulkan-drivers
Section: utils
Priority: optional
Description: Órbita desktop utilities
 Integrated cloud explorer, clipboard manager and screenshot editor.
CONTROL
dpkg-deb --root-owner-group --build "$stage" "$output/orbita_${version}_${architecture}.deb"
