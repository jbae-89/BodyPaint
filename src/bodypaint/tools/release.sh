#!/usr/bin/env bash
# Build, test on the real engine, and file this version under ../../releases/:
#   bodypaint-X.Y.Z.zip      the plugin package, to install in SolidCraft
#   bodypaint-X.Y.Z-src.zip  the source (for the release page)
# Refuses to overwrite a version that's already there: bump bodypaint-src/Cargo.toml and bodypaint/plugin.json first.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' bodypaint-src/Cargo.toml | head -1)
releases=$(realpath -m ../../releases)
mkdir -p "$releases"
pkg="$releases/bodypaint-$version.zip"
src="$releases/bodypaint-$version-src.zip"
for f in "$pkg" "$src"; do
  [[ -e "$f" ]] && { echo "$f exists: bump the version in bodypaint-src/Cargo.toml and bodypaint/plugin.json" >&2; exit 1; }
done
grep -q "^## $version\b" CHANGELOG.md || { echo "CHANGELOG.md has no '## $version' section" >&2; exit 1; }

nix develop -c ./build.sh --test

tmp=$(mktemp -u --suffix=.zip)
nix develop -c zip -qr "$tmp" README.md CHANGELOG.md LICENSE-MIT LICENSE-APACHE LICENSE-BRAND NOTICE docs build.sh flake.nix flake.lock .gitignore bodypaint bodypaint-src tools \
  -x 'bodypaint/bodypaint.wasm' '*/target/*' '*/__pycache__/*'
mv "$tmp" "$src"
cp bodypaint.zip "$pkg"
ls -l "$pkg" "$src"
