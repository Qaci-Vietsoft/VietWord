#!/bin/sh
# Packs the release build for Linux into one .zip with a folder in it.
# Run from the repository's root on Linux: sh tools/linux/package.sh <version> <out dir>
set -eu

version="$1"
out="$2"
here="tools/linux"
name="VietWord-v$version-linux-x64"
folder="$out/$name"

mkdir -p "$folder"
for bin in vietword vietsoft-mcp vietword-cli; do
    install -m 755 "target/release/$bin" "$folder/$bin"
done
install -m 755 "$here/cai-dat.sh" "$folder/cai-dat.sh"
cp "$here/vn.vietsoft.vietword.desktop" crates/vw-layout/assets/fonts/OFL.txt "$folder/"
cp crates/vw-app/assets/brand/vietword-256.png "$folder/vietword.png"
sed "s/@VERSION@/$version/g" "$here/HUONG-DAN.txt" > "$folder/HUONG-DAN.txt"

(cd "$out" && zip -qr "$name.zip" "$name")
rm -r "$folder"
