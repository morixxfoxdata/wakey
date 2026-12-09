#!/bin/sh
# Build dist/Wakey-<version>.dmg (Wakey.app + Applications shortcut).
#
# Notarization runs when NOTARY_PROFILE names a notarytool keychain profile:
#   xcrun notarytool store-credentials wakey-notary \
#     --apple-id <Apple ID> --team-id <Team ID> --password <app-specific password>
#   NOTARY_PROFILE=wakey-notary ./scripts/dmg.sh
set -eu
cd "$(dirname "$0")/.."

./scripts/bundle.sh

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
DMG=dist/Wakey-$VERSION.dmg
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

cp -R dist/Wakey.app "$STAGE/"
ln -s /Applications "$STAGE/Applications"
rm -f "$DMG"
hdiutil create -volname "Wakey $VERSION" -srcfolder "$STAGE" \
  -fs HFS+ -format UDZO -imagekey zlib-level=9 -ov "$DMG" >/dev/null

SIGN_ID=${SIGN_ID:-$(security find-identity -v -p codesigning \
  | sed -n 's/.*"\(Developer ID Application: .*\)"/\1/p' | head -1)}
if [ -n "$SIGN_ID" ] && [ "$SIGN_ID" != "-" ]; then
  codesign --force --timestamp --sign "$SIGN_ID" "$DMG"
fi

if [ -n "${NOTARY_PROFILE:-}" ]; then
  xcrun notarytool submit "$DMG" --keychain-profile "$NOTARY_PROFILE" --wait
  xcrun stapler staple "$DMG"
  spctl --assess --type open --context context:primary-signature -v "$DMG"
else
  echo "note: not notarized (set NOTARY_PROFILE to notarize)" >&2
fi
echo "built $DMG"
