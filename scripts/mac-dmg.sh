#!/bin/bash
# Packs the built SUBNET into SUBNET.app and SUBNET.dmg. Runs on a Mac, from the repository's root.
set -euo pipefail
version=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
out=target/mac
app=$out/dmg/SUBNET.app
rm -rf "$out"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$out/icon.iconset"
cp target/release/SUBNET "$app/Contents/MacOS/SUBNET"
for s in 16 32 128 256 512; do
  sips -s format png -z $s $s assets/brand/app-icon.png --out "$out/icon.iconset/icon_${s}x${s}.png" >/dev/null
  sips -s format png -z $((s * 2)) $((s * 2)) assets/brand/app-icon.png --out "$out/icon.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$out/icon.iconset" -o "$app/Contents/Resources/SUBNET.icns"
cat > "$app/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>SUBNET</string>
  <key>CFBundleIdentifier</key><string>space.tentix.subnet</string>
  <key>CFBundleExecutable</key><string>SUBNET</string>
  <key>CFBundleIconFile</key><string>SUBNET</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>SUBNET braucht das Mikrofon für Anrufe und Sprachkanäle.</string>
</dict></plist>
P
plutil -lint "$app/Contents/Info.plist"
# shortcut: signed ad hoc, so macOS warns on first start; needs an Apple developer account to go away
codesign --force --deep --sign - "$app"
codesign --verify --strict "$app"
ln -s /Applications "$out/dmg/Applications"
image_size_mb=$(($(du -sm "$out/dmg" | cut -f1) + 512))
hdiutil create -size "${image_size_mb}m" -fs HFS+ -volname SUBNET -srcfolder "$out/dmg" -format UDZO -ov "$out/SUBNET.dmg"
