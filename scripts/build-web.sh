#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="${TACT_WASM_OUT_DIR:-$ROOT/site/public/wasm}"

cd "$ROOT"
mkdir -p "$OUT_DIR"

echo "==> Building tact-web (wasm32-unknown-unknown release)..."
cargo build \
  --manifest-path "$ROOT/Cargo.toml" \
  -p tact-web \
  --target wasm32-unknown-unknown \
  --release

WASM_IN="${CARGO_TARGET_DIR:-$ROOT/target}/wasm32-unknown-unknown/release/tact_web.wasm"

echo "==> Generating JS/TS bindings via wasm-bindgen..."
wasm-bindgen \
  "$WASM_IN" \
  --target web \
  --out-dir "$OUT_DIR"

WASM_OUT="$OUT_DIR/tact_web_bg.wasm"
if command -v wasm-opt >/dev/null 2>&1; then
  echo "==> Optimizing Wasm binary with wasm-opt -Os..."
  wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext "$WASM_OUT" -o "$WASM_OUT"
fi

echo "==> Built Tact WebAssembly assets in $OUT_DIR:"
ls -lh \
  "$OUT_DIR/tact_web.js" \
  "$OUT_DIR/tact_web.d.ts" \
  "$OUT_DIR/tact_web_bg.wasm" \
  "$OUT_DIR/tact_web_bg.wasm.d.ts"
