#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

VERSION="${TACT_VERSION:-0.1.0}"
ARCH="$(uname -m)"

"$ROOT_DIR/scripts/bundle-macos.sh"

APP_DIR="$ROOT_DIR/target/release/Tact.app"
STAGING_DIR="$ROOT_DIR/target/release/dmg-staging"
DMG_PATH="$ROOT_DIR/target/release/Tact-${VERSION}-${ARCH}.dmg"

rm -rf "$STAGING_DIR" "$DMG_PATH"
mkdir -p "$STAGING_DIR"

ditto "$APP_DIR" "$STAGING_DIR/Tact.app"
ln -s /Applications "$STAGING_DIR/Applications"

echo "Creating compressed disk image: $DMG_PATH..."
hdiutil create \
    -volname "Tact ${VERSION}" \
    -srcfolder "$STAGING_DIR" \
    -ov \
    -format UDZO \
    -imagekey zlib-level=9 \
    "$DMG_PATH" >/dev/null

rm -rf "$STAGING_DIR"

SIGN_ID="${CODESIGN_IDENTITY:-}"
if [[ -z "$SIGN_ID" ]]; then
    SIGN_ID="$(security find-identity -v -p codesigning 2>/dev/null | grep -m1 '"Apple Development:' | awk '{print $2}' || true)"
fi
if [[ -n "$SIGN_ID" ]]; then
    codesign --force --sign "$SIGN_ID" "$DMG_PATH" >/dev/null 2>&1 || true
fi

hdiutil verify "$DMG_PATH" >/dev/null

DMG_SIZE=$(ls -lh "$DMG_PATH" | awk '{print $5}')
DMG_SHA256=$(shasum -a 256 "$DMG_PATH" | awk '{print $1}')
echo "Built installer DMG: $DMG_PATH ($DMG_SIZE)"
echo "SHA-256: $DMG_SHA256"
