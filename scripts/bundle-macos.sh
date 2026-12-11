#!/usr/bin/env bash
set -euo pipefail

INSTALL_TO_APPLICATIONS=false
if [[ "${1:-}" == "--install" ]]; then
    INSTALL_TO_APPLICATIONS=true
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "Building Tact Release binary..."
cargo build --release

APP_DIR="$ROOT_DIR/target/release/Tact.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"

rm -rf "$APP_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

cp "$ROOT_DIR/target/release/tact" "$MACOS_DIR/tact"
chmod +x "$MACOS_DIR/tact"

if [[ -d "$ROOT_DIR/assets/packs" ]]; then
    cp -R "$ROOT_DIR/assets/packs" "$RESOURCES_DIR/packs"
fi

BASE_ICON_PNG="$ROOT_DIR/target/release/tact-icon-512.png"
ICONSET_DIR="$ROOT_DIR/target/release/Tact.iconset"
rm -rf "$ICONSET_DIR" "$BASE_ICON_PNG"
mkdir -p "$ICONSET_DIR"
python3 "$ROOT_DIR/scripts/generate-icon.py" "$BASE_ICON_PNG"
sips -z 16 16     "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_16x16.png"      >/dev/null
sips -z 32 32     "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_16x16@2x.png"   >/dev/null
sips -z 32 32     "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_32x32.png"      >/dev/null
sips -z 64 64     "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_32x32@2x.png"   >/dev/null
sips -z 128 128   "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_128x128.png"    >/dev/null
sips -z 256 256   "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_128x128@2x.png" >/dev/null
sips -z 256 256   "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_256x256.png"    >/dev/null
sips -z 512 512   "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_256x256@2x.png" >/dev/null
sips -z 512 512   "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_512x512.png"    >/dev/null
sips -z 1024 1024 "$BASE_ICON_PNG" --out "$ICONSET_DIR/icon_512x512@2x.png" >/dev/null
iconutil -c icns "$ICONSET_DIR" -o "$RESOURCES_DIR/AppIcon.icns"
rm -rf "$ICONSET_DIR" "$BASE_ICON_PNG"

cat > "$CONTENTS_DIR/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>Tact</string>
    <key>CFBundleExecutable</key>
    <string>tact</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>io.tact.app</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Tact</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.1.0</string>
    <key>CFBundleVersion</key>
    <string>0.1.0</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>LSUIElement</key>
    <true/>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

SIGN_ID="${CODESIGN_IDENTITY:-}"
if [[ -z "$SIGN_ID" ]]; then
    SIGN_ID="$(security find-identity -v -p codesigning 2>/dev/null | grep -m1 '"Apple Development:' | awk '{print $2}' || true)"
fi

if [[ -n "$SIGN_ID" ]]; then
    echo "Signing $APP_DIR with Apple Development identity ($SIGN_ID)..."
    if codesign --force --deep --sign "$SIGN_ID" "$APP_DIR"; then
        echo "Signed with persistent identity: $SIGN_ID"
    else
        echo "Note: persistent signing failed (keychain locked or unavailable); falling back to ad-hoc signing."
        codesign --force --deep --sign - "$APP_DIR"
    fi
else
    echo "No Apple Development identity found; using ad-hoc signing."
    codesign --force --deep --sign - "$APP_DIR"
fi
codesign --verify --deep --strict "$APP_DIR"

BIN_SIZE=$(ls -lh "$MACOS_DIR/tact" | awk '{print $5}')
echo "Built $APP_DIR (binary: $BIN_SIZE)"

if [[ "$INSTALL_TO_APPLICATIONS" == true ]]; then
    INSTALL_DIR="/Applications/Tact.app"
    rm -rf "$INSTALL_DIR"
    ditto "$APP_DIR" "$INSTALL_DIR"
    codesign --verify --deep --strict "$INSTALL_DIR"
    echo "Installed $INSTALL_DIR"
    echo "Launch with: open \"$INSTALL_DIR\""
else
    echo "Launch with: open \"$APP_DIR\""
fi
