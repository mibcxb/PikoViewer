#!/usr/bin/env bash
set -euo pipefail

arch="${1:?usage: package-linux.sh <x64|arm64>}"
case "$arch" in
  x64) expected_arch="x86_64" ;;
  arm64) expected_arch="aarch64" ;;
  *)
    echo "Unsupported Linux architecture: $arch" >&2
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

machine="$(uname -m)"
if [[ "$machine" != "$expected_arch" ]]; then
  echo "Runner architecture mismatch: expected $expected_arch, got $machine" >&2
  exit 1
fi

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
stage="$release_dir/linux-package"
rm -rf "$stage"
mkdir -p "$stage"
cp "$binary" "$stage/PikoViewer"
chmod +x "$stage/PikoViewer"

for name in LICENSE NOTICE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt; do
  if [[ ! -f "$root/$name" ]]; then
    echo "Missing notice file: $root/$name" >&2
    exit 1
  fi
  cp "$root/$name" "$stage/$name"
done

zip_path="$release_dir/PikoViewer-${version}-linux-${arch}.zip"
rm -f "$zip_path"
(
  cd "$stage"
  zip -q -r "$zip_path" \
    PikoViewer LICENSE NOTICE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt
)
rm -rf "$stage"

echo "Packaged: $zip_path"
