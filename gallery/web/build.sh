#!/usr/bin/env bash
# The gallery for a browser, as a static site in one directory: what the
# Pages workflow publishes, and what any static server shows locally.
#
#     gallery/web/build.sh [out]        # default out: target/gallery-web
#     python3 -m http.server -d target/gallery-web
#
# Needs wasm-bindgen-cli at the version Cargo.lock has for wasm-bindgen, as
# the bindings and the crate must match.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
out=${1:-$root/target/gallery-web}

want=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/version = |"/, ""); print; exit }' "$root/Cargo.lock")
have=$(wasm-bindgen --version | awk '{ print $2 }')
if [ "$want" != "$have" ]; then
  echo "wasm-bindgen $have is on PATH; Cargo.lock wants $want:" >&2
  echo "  cargo install --locked wasm-bindgen-cli --version $want" >&2
  exit 1
fi

wasm=$root/target/wasm32-unknown-unknown/release/unit-gallery.wasm
rm -rf "$out"
mkdir -p "$out/blitz"

# The page a browser lays out and draws (`web`).
cargo build --manifest-path "$root/Cargo.toml" -p unit-gallery --release \
  --target wasm32-unknown-unknown --no-default-features --features web
wasm-bindgen --target web --no-typescript --out-dir "$out" "$wasm"
cp "$root/gallery/web/index.html" "$out/"

# The same page laid out and drawn by Blitz into a canvas (`native`, for
# wasm32), under blitz/: what a window shows, glass and all. The two builds
# write the one file, so each is bound before the next is built. With wasm's
# SIMD, which Vello has code for and a browser has had since 2023 at the
# latest: a path's strips are drawn in a quarter of the time.
RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+simd128" cargo build --manifest-path "$root/Cargo.toml" -p unit-gallery --release \
  --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$out/blitz" "$wasm"
cp "$root/gallery/blitz/index.html" "$out/blitz/"
# Pages runs Jekyll over a site unless told not to.
touch "$out/.nojekyll"
du -sh "$out"
