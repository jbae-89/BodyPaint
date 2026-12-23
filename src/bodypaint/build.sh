#!/usr/bin/env bash
# Build BodyPaint: test the logic, compile the component, make the icons, pack the zip.
#
#   ./build.sh          builds bodypaint/bodypaint.wasm and bodypaint.zip
#   ./build.sh --test   also runs SolidCraft's own checks and the tests on the real engine (needs solidcraft-cli)
#
# Needs: Rust with the wasm32-unknown-unknown target, wasm-tools, zip, python3
# (`nix develop` gives you all of them).
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/bodypaint-src/target"

version=$(sed -n 's/^version = "\(.*\)"/\1/p' bodypaint-src/Cargo.toml | head -1)
grep -qF "\"version\": \"$version\"" bodypaint/plugin.json || { echo "plugin.json and Cargo.toml ($version) have different versions" >&2; exit 1; }

echo "== tests"
(cd bodypaint-src && cargo test --quiet)
python3 tools/gen_icons.py bodypaint/icons

echo "== component"
# the compiler writes source paths into the component: keep the builder's home folder out of them
(cd bodypaint-src && RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/bodypaint --remap-path-prefix=$HOME=/home" \
  cargo build --quiet --release --lib --target wasm32-unknown-unknown)
wasm-tools component new bodypaint-src/target/wasm32-unknown-unknown/release/bodypaint.wasm -o bodypaint/bodypaint.wasm
wasm-tools validate bodypaint/bodypaint.wasm
if grep -aqF "$HOME" bodypaint/bodypaint.wasm; then echo "bodypaint.wasm names your home folder ($HOME)" >&2; exit 1; fi

echo "== package"
rm -f bodypaint.zip
(cd bodypaint && zip -qr ../bodypaint.zip plugin.json bodypaint.wasm icons)
# the licences go with it: BodyPaint's own, and those of the crates compiled into the component
python3 tools/licenses.py THIRD-PARTY-LICENSES.txt
zip -qj bodypaint.zip NOTICE LICENSE-MIT LICENSE-APACHE LICENSE-BRAND THIRD-PARTY-LICENSES.txt
ls -l bodypaint.zip

if [ "${1:-}" = "--test" ]; then
  # The AppImage installs its CLI wrapper in ~/.local/bin, which may not be on PATH.
  export SOLIDCRAFT_CLI=${SOLIDCRAFT_CLI:-$(command -v solidcraft-cli || echo "$HOME/.local/bin/solidcraft-cli")}
  echo "== SolidCraft's checks"
  "$SOLIDCRAFT_CLI" plugin check bodypaint.zip
  "$SOLIDCRAFT_CLI" plugin test bodypaint --require-cases
  echo "== the real engine"
  python3 tools/hosttest.py
fi
echo "Install bodypaint.zip in SolidCraft: Preferences > Plugins > Install plugin..."
