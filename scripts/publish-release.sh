#!/usr/bin/env bash
# Publish or update a GitHub Release for PikoViewer (called from release.yml).
#
# Usage: scripts/publish-release.sh <tag> <version> <target-sha> [allow-overwrite]
#
# Behavior:
#   - Release missing (gh release view reports an explicit 404 / release not found):
#     `gh release create <tag> --title "PikoViewer <version>" --generate-notes
#     --target <target-sha> <assets...>`.
#   - gh release view fails for any other reason (timeout, 5xx, auth, rate limit,
#     generic error): print diagnostics and fail closed without creating/uploading.
#   - Release already exists and allow-overwrite is not "true": fail without
#     modifying the existing release (no --clobber).
#   - Release already exists and allow-overwrite is "true": replace assets with
#     `gh release upload <tag> --clobber <assets...>`. This only replaces the
#     existing Release assets; it does not change the Release's tag target or
#     release notes.
#
# Expected assets: PikoViewer.exe, exactly the five platform zips produced by
# release.yml (windows-x64-portable, macos-arm64, macos-x64, linux-x64,
# linux-arm64), SHA256SUMS.txt, LICENSE, NOTICE, THIRD_PARTY_NOTICES.md,
# THIRD_PARTY_LICENSES.txt.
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

expected_zips=(
  "dist/PikoViewer-${version}-windows-x64-portable.zip"
  "dist/PikoViewer-${version}-macos-arm64.zip"
  "dist/PikoViewer-${version}-macos-x64.zip"
  "dist/PikoViewer-${version}-linux-x64.zip"
  "dist/PikoViewer-${version}-linux-arm64.zip"
)

actual_zips=()
while IFS= read -r zip; do
  [[ -n "$zip" ]] && actual_zips+=("$zip")
done < <(compgen -G "dist/PikoViewer-*.zip" || true)

if [[ ${#actual_zips[@]} -ne 5 ]]; then
  echo "error: expected exactly 5 platform zip assets in dist/, found ${#actual_zips[@]}" >&2
  if [[ ${#actual_zips[@]} -gt 0 ]]; then
    printf '  found: %s\n' "${actual_zips[@]}" >&2
  fi
  exit 1
fi
for expected in "${expected_zips[@]}"; do
  if [[ ! -f "$expected" ]]; then
    echo "error: missing release asset: $expected" >&2
    exit 1
  fi
done
for zip in "${actual_zips[@]}"; do
  known=0
  for expected in "${expected_zips[@]}"; do
    if [[ "$zip" == "$expected" ]]; then
      known=1
      break
    fi
  done
  if [[ "$known" -ne 1 ]]; then
    echo "error: unexpected release zip asset: $zip" >&2
    exit 1
  fi
done

assets=(
  dist/PikoViewer.exe
  "${expected_zips[@]}"
  dist/SHA256SUMS.txt
  LICENSE
  NOTICE
  THIRD_PARTY_NOTICES.md
  THIRD_PARTY_LICENSES.txt
)

for asset in dist/PikoViewer.exe dist/SHA256SUMS.txt LICENSE NOTICE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt; do
  if [[ ! -f "$asset" ]]; then
    echo "error: missing release asset: $asset" >&2
    exit 1
  fi
done

set +e
view_output="$(gh release view "$tag" 2>&1)"
view_rc=$?
set -e

if [[ "$view_rc" -eq 0 ]]; then
  if [[ "$allow_overwrite" == "true" ]]; then
    echo "Release $tag already exists; replacing assets because allow_overwrite_release=true (tag target and release notes are not changed)."
    gh release upload "$tag" --clobber "${assets[@]}"
  else
    echo "error: GitHub Release '$tag' already exists; refusing to overwrite its assets." >&2
    echo "To replace assets on an existing release, rerun workflow_dispatch with allow_overwrite_release=true." >&2
    exit 1
  fi
else
  view_lower="$(printf '%s' "$view_output" | tr '[:upper:]' '[:lower:]')"
  case "$view_lower" in
    *"http 404"*|*"release not found"*|*"404 not found"*)
      gh release create "$tag" --title "PikoViewer ${version}" --generate-notes --target "$target_sha" "${assets[@]}"
      ;;
    *)
      echo "error: gh release view '$tag' failed with exit code $view_rc; refusing to create or upload." >&2
      if [[ -n "$view_output" ]]; then
        echo "gh output:" >&2
        printf '%s\n' "$view_output" >&2
      else
        echo "gh output: (empty)" >&2
      fi
      exit 1
      ;;
  esac
fi
