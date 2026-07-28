#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 3 ]]; then
    echo "Usage: $0 <WattSeal binary> <output.dmg> <app version>" >&2
    exit 2
fi

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BINARY_PATH="$1"
OUTPUT_DMG="$2"
APP_VERSION="$3"

if [[ "$BINARY_PATH" != /* ]]; then
    BINARY_PATH="$PWD/$BINARY_PATH"
fi
if [[ "$OUTPUT_DMG" != /* ]]; then
    OUTPUT_DMG="$PWD/$OUTPUT_DMG"
fi
if [[ ! -f "$BINARY_PATH" ]]; then
    echo "WattSeal binary not found: $BINARY_PATH" >&2
    exit 1
fi

SHORT_VERSION="${APP_VERSION%%-*}"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

APP_DIR="$WORK_DIR/WattSeal.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"
ICONSET_DIR="$WORK_DIR/WattSeal.iconset"
DMG_ROOT="$WORK_DIR/dmg-root"

mkdir -p "$MACOS_DIR" "$RESOURCES_DIR" "$ICONSET_DIR" "$DMG_ROOT"
install -m 755 "$BINARY_PATH" "$MACOS_DIR/WattSeal"

make_icon() {
    local pixels="$1"
    local filename="$2"
    sips -z "$pixels" "$pixels" "$REPO_ROOT/resources/icon.png" \
        --out "$ICONSET_DIR/$filename" >/dev/null
}

make_icon 16 icon_16x16.png
make_icon 32 icon_16x16@2x.png
make_icon 32 icon_32x32.png
make_icon 64 icon_32x32@2x.png
make_icon 128 icon_128x128.png
make_icon 256 icon_128x128@2x.png
make_icon 256 icon_256x256.png
make_icon 512 icon_256x256@2x.png
make_icon 512 icon_512x512.png
make_icon 1024 icon_512x512@2x.png
iconutil -c icns "$ICONSET_DIR" -o "$RESOURCES_DIR/WattSeal.icns"

PLIST_PATH="$CONTENTS_DIR/Info.plist"
plutil -create xml1 "$PLIST_PATH"
plutil -insert CFBundleDevelopmentRegion -string en "$PLIST_PATH"
plutil -insert CFBundleDisplayName -string WattSeal "$PLIST_PATH"
plutil -insert CFBundleExecutable -string WattSeal "$PLIST_PATH"
plutil -insert CFBundleIconFile -string WattSeal "$PLIST_PATH"
plutil -insert CFBundleIdentifier -string io.github.nuk3zz.wattseal "$PLIST_PATH"
plutil -insert CFBundleInfoDictionaryVersion -string "6.0" "$PLIST_PATH"
plutil -insert CFBundleName -string WattSeal "$PLIST_PATH"
plutil -insert CFBundlePackageType -string APPL "$PLIST_PATH"
plutil -insert CFBundleShortVersionString -string "$SHORT_VERSION" "$PLIST_PATH"
plutil -insert CFBundleVersion -string "$SHORT_VERSION" "$PLIST_PATH"
plutil -insert LSMinimumSystemVersion -string "11.0" "$PLIST_PATH"
plutil -insert NSHighResolutionCapable -bool true "$PLIST_PATH"

# Ad-hoc signing keeps the bundle internally consistent. Public notarization
# can be added later when an Apple Developer ID certificate is available.
codesign --force --deep --sign - --timestamp=none "$APP_DIR"
codesign --verify --deep --strict "$APP_DIR"

ditto "$APP_DIR" "$DMG_ROOT/WattSeal.app"
ln -s /Applications "$DMG_ROOT/Applications"

rm -f "$OUTPUT_DMG"
hdiutil create \
    -volname WattSeal \
    -srcfolder "$DMG_ROOT" \
    -format UDZO \
    -ov \
    "$OUTPUT_DMG"
hdiutil verify "$OUTPUT_DMG"
