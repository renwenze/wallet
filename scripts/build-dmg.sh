#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
TAURI_DIR="$ROOT_DIR/src-tauri"
CARGO_BIN="${CARGO_BIN:-$HOME/.cargo/bin/cargo}"

echo "==> [1/3] 编译 Release 版 Wallet..."
(cd "$TAURI_DIR" && ("$CARGO_BIN" build --release --offline || "$CARGO_BIN" build --release))

APP_NAME="Wallet"
VERSION="0.1.0"
BUNDLE_DIR="$TAURI_DIR/target/release/bundle"
APP_DIR="$BUNDLE_DIR/macos/${APP_NAME}.app"
DMG_DIR="$BUNDLE_DIR/dmg"
DMG_PATH="$DMG_DIR/${APP_NAME}_${VERSION}_aarch64.dmg"
STAGING_DIR="$(mktemp -d /tmp/wallet_dmg_stage.XXXXXX)"

trap 'rm -rf "$STAGING_DIR"' EXIT

echo "==> [2/3] 组装并签名 ${APP_NAME}.app..."
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources" "$DMG_DIR"

cp "$TAURI_DIR/target/release/wallet" "$APP_DIR/Contents/MacOS/wallet"
chmod +x "$APP_DIR/Contents/MacOS/wallet"
cp "$TAURI_DIR/icons/icon.icns" "$APP_DIR/Contents/Resources/icon.icns"
printf 'APPL????' > "$APP_DIR/Contents/PkgInfo"

cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>zh_CN</string>
  <key>CFBundleDisplayName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleExecutable</key>
  <string>wallet</string>
  <key>CFBundleIconFile</key>
  <string>icon.icns</string>
  <key>CFBundleIdentifier</key>
  <string>com.wallet.desktop</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

codesign --force --deep --sign - "$APP_DIR"

echo "==> [3/3] 生成 DMG 镜像..."
cp -R "$APP_DIR" "$STAGING_DIR/${APP_NAME}.app"
ln -s /Applications "$STAGING_DIR/Applications"
rm -f "$DMG_PATH"
hdiutil create -volname "$APP_NAME" -srcfolder "$STAGING_DIR" -ov -format UDZO "$DMG_PATH"
cp "$DMG_PATH" "$ROOT_DIR/${APP_NAME}_${VERSION}_aarch64.dmg"

echo "DMG 已生成: $ROOT_DIR/${APP_NAME}_${VERSION}_aarch64.dmg"
