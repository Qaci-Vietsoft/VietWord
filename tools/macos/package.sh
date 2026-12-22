#!/bin/sh
# Packs the release builds for Apple silicon and Intel into one VietWord.app, then a .dmg.
# Run from the repository's root on macOS: sh tools/macos/package.sh <version> <out dir>
set -eu

version="$1"
out="$2"
here="tools/macos"
app="$out/VietWord.app"
# The launcher installs from the zip; people downloading by hand open the .dmg. Both hold the
# same app, which runs on Apple silicon and Intel.
zip="$out/VietWord-v$version-macos-arm64.zip"
dmg="$out/VietWord-v$version-macos.dmg"

rm -rf "$out"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

# One file that runs on both kinds of Mac.
for bin in vietword vietsoft-mcp vietword-cli; do
    lipo -create \
        "target/aarch64-apple-darwin/release/$bin" \
        "target/x86_64-apple-darwin/release/$bin" \
        -output "$app/Contents/MacOS/$bin"
done
lipo -info "$app/Contents/MacOS/vietword"

sed "s/@VERSION@/$version/g" "$here/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
cp crates/vw-layout/assets/fonts/OFL.txt "$app/Contents/Resources/OFL.txt"

# The icon, from the brand picture.
work=$(mktemp -d)
icons="$work/VietWord.iconset"
mkdir -p "$icons"
picture=crates/vw-app/assets/brand/vietword-256.png
for size in 16 32 128 256; do
    sips -z "$size" "$size" "$picture" --out "$icons/icon_${size}x${size}.png" > /dev/null
    double=$((size * 2))
    sips -z "$double" "$double" "$picture" --out "$icons/icon_${size}x${size}@2x.png" > /dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/VietWord.icns"

# Not signed by a developer: signed ad hoc, so Apple silicon runs it once the person allows it.
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"

# The disk image: the app, a link to Applications, and how to open it the first time.
stage="$work/dmg"
mkdir -p "$stage"
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
cp "$here/HUONG-DAN.txt" "$stage/HUONG-DAN.txt"
hdiutil create -volname "VietWord" -srcfolder "$stage" -ov -format UDZO "$dmg"
# ditto keeps the app's signature and links as macOS expects them.
ditto -c -k --keepParent "$app" "$zip"

(cd "$out" && shasum -a 256 "$(basename "$zip")" "$(basename "$dmg")" > SHA256SUMS-macos.txt)
cat "$out/SHA256SUMS-macos.txt"
