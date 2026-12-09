#!/bin/sh
# Build dist/Wakey.app: universal (Apple silicon + Intel), menu bar only.
#
# Signing: uses the first "Developer ID Application" identity in the keychain
# (hardened runtime + timestamp, ready for notarization). Override with
# SIGN_ID="<identity>" or SIGN_ID=- for ad-hoc.
set -eu
cd "$(dirname "$0")/.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
BUNDLE_ID=${BUNDLE_ID:-local.wakey}

for t in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --target "$t"
done

APP=dist/Wakey.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/wakey" \
  target/aarch64-apple-darwin/release/wakey \
  target/x86_64-apple-darwin/release/wakey

# App icon (.icns) from a rendered 1024px PNG.
ICON_TMP=$(mktemp -d)
swift scripts/make-icon.swift "$ICON_TMP/icon.png"
SET="$ICON_TMP/Wakey.iconset"
mkdir "$SET"
for s in 16 32 128 256 512; do
  sips -z $s $s "$ICON_TMP/icon.png" --out "$SET/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d "$ICON_TMP/icon.png" --out "$SET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$SET" -o "$APP/Contents/Resources/Wakey.icns"
rm -rf "$ICON_TMP"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Wakey</string>
  <key>CFBundleDisplayName</key><string>Wakey</string>
  <key>CFBundleIdentifier</key><string>${BUNDLE_ID}</string>
  <key>CFBundleExecutable</key><string>wakey</string>
  <key>CFBundleIconFile</key><string>Wakey</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

if [ -z "${SIGN_ID:-}" ]; then
  SIGN_ID=$(security find-identity -v -p codesigning \
    | sed -n 's/.*"\(Developer ID Application: .*\)"/\1/p' | head -1)
fi
if [ -z "$SIGN_ID" ] || [ "$SIGN_ID" = "-" ]; then
  echo "warning: no Developer ID found, signing ad-hoc (Gatekeeper will block it on other Macs)" >&2
  codesign --force --sign - "$APP"
else
  codesign --force --options runtime --timestamp --sign "$SIGN_ID" "$APP"
fi
codesign --verify --strict "$APP"
echo "built $APP ($VERSION)"
