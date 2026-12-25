#!/usr/bin/env bash
set -euo pipefail

# Netlify Linux muhitida Rust va wasm-bindgen versiyalarini bir xil saqlaymiz.
if [[ "${NETLIFY:-}" == "true" ]]; then
  rustup toolchain install 1.100.1 --profile minimal --target wasm32-unknown-unknown
  export RUSTUP_TOOLCHAIN=1.100.1
  directory="$(mktemp -d)"
  trap 'rm -rf "$directory"' EXIT
  release="wasm-bindgen-0.2.131-x86_64-unknown-linux-musl"
  curl -fsSL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.131/$release.tar.gz" -o "$directory/archive.tar.gz"
  echo "98086fb6ceb07d67906c476c7d1ea86fa1a0c6b8ccf5d1023acdaf7088fec862  $directory/archive.tar.gz" | sha256sum -c -
  tar -xzf "$directory/archive.tar.gz" -C "$directory"
  export PATH="$directory/$release:$PATH"
fi

cargo build --locked --release --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir netlify/wasm --out-name translator \
  target/wasm32-unknown-unknown/release/first_rust_project.wasm
