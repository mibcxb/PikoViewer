#!/usr/bin/env bash
# Publish or update a GitHub Release for PikoViewer (called from release.yml).
#
# Usage: scripts/publish-release.sh <tag> <version> <target-sha> [allow-overwrite]
#
# Behavior:
#   - Release missing: `gh release create <tag> --title "PikoViewer <version>"
#     --generate-notes --target <target-sha> <assets...>`.
#   - Release already exists and allow-overwrite is not "true": fail without
#     modifying the existing release (no --clobber).
#   - Release already exists and allow-overwrite is "true": replace assets with
#     `gh release upload <tag> --clobber <assets...>`.
set -euo pipefail

if [[ $# -lt 3 || $# -gt 4 ]]; then
  echo "usage: $0 <tag> <version> <target-sha> [allow-overwrite]" >&2
  exit 2
fi

tag="$1"
version="$2"
target_sha="$3"
allow_overwrite="${4:-false}"

if [[ ! "$target_sha" =~ ^[0-9a-fA-F]{40}$ ]]; then
  echo "error: target commit must be a full 40-character commit SHA (got '$target_sha')" >&2
  exit 2
fi

if [[ -z "$tag" || -z "$version" ]]; then
  echo "error: tag and version must not be empty" >&2
  exit 2
fi

assets=(
  dist/PikoViewer.exe
  dist/PikoViewer-*.zip
  dist/SHA256SUMS.txt
  LICENSE
  NOTICE
  THIRD_PARTY_NOTICES.md
  THIRD_PARTY_LICENSES.txt
)

if ! compgen -G "dist/PikoViewer-*.zip" >/dev/null; then
  echo "error: no dist/PikoViewer-*.zip release assets found" >&2
  exit 1
fi
for asset in dist/PikoViewer.exe dist/SHA256SUMS.txt LICENSE NOTICE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt; do
  if [[ ! -f "$asset" ]]; then
    echo "error: missing release asset: $asset" >&2
    exit 1
  fi
done

if gh release view "$tag" >/dev/null 2>&1; then
  if [[ "$allow_overwrite" == "true" ]]; then
    echo "Release $tag already exists; replacing assets because allow_overwrite_release=true."
    gh release upload "$tag" --clobber "${assets[@]}"
  else
    echo "error: GitHub Release '$tag' already exists; refusing to overwrite its assets." >&2
    echo "To replace assets on an existing release, rerun workflow_dispatch with allow_overwrite_release=true." >&2
    exit 1
  fi
else
  gh release create "$tag" --title "PikoViewer ${version}" --generate-notes --target "$target_sha" "${assets[@]}"
fi
