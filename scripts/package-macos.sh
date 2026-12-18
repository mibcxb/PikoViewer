#!/usr/bin/env bash
set -euo pipefail

arch="${1:?usage: package-macos.sh <arm64|x64>}"
case "$arch" in
  arm64) expected_arch="arm64" ;;
  x64) expected_arch="x86_64" ;;
  *)
    echo "Unsupported macOS architecture: $arch" >&2
    exit 2
    ;;
esac

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
release_dir="$root/target/release"
binary="$release_dir/PikoViewer"

if [[ ! -f "$binary" ]]; then
  echo "Missing release executable: $binary. Run cargo build --release first." >&2
  exit 1
fi

actual_arch="$(lipo -archs "$binary")"
if [[ "$actual_arch" != *"$expected_arch"* ]]; then
  echo "Binary architecture mismatch: expected $expected_arch, got $actual_arch" >&2
  exit 1
fi

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
stage="$release_dir/macos-package"
app="$stage/PikoViewer.app"
rm -rf "$stage"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/PikoViewer"
chmod +x "$app/Contents/MacOS/PikoViewer"

cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>zh_CN</string>
  <key>CFBundleDisplayName</key>
  <string>PikoViewer</string>
  <key>CFBundleExecutable</key>
  <string>PikoViewer</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundleIdentifier</key>
  <string>org.mibcxb.pikoviewer</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>PikoViewer</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${version}</string>
  <key>CFBundleVersion</key>
  <string>${version}</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.graphics-design</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSPrincipalClass</key>
  <string>NSApplication</string>
</dict>
</plist>
EOF

src_icon="$root/assets/branding/logo-512.png"
iconset="$release_dir/AppIcon.iconset"
rm -rf "$iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$src_icon" --out "$iconset/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "$double" "$double" "$src_icon" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/AppIcon.icns"
rm -rf "$iconset"

codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"

for name in LICENSE NOTICE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt; do
  if [[ ! -f "$root/$name" ]]; then
    echo "Missing notice file: $root/$name" >&2
    exit 1
  fi
  cp "$root/$name" "$stage/$name"
done

zip_path="$release_dir/PikoViewer-${version}-macos-${arch}.zip"
rm -f "$zip_path"
(
  cd "$stage"
  zip -q -r -y "$zip_path" \
    PikoViewer.app LICENSE NOTICE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt
)
rm -rf "$stage"

echo "Packaged: $zip_path"
