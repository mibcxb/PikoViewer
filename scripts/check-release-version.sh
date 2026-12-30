#!/usr/bin/env bash
# Validate that the release workflow is allowed to run for this trigger.
#
# Usage: scripts/check-release-version.sh <event_name> <ref_type> <ref_name> [Cargo.toml]
#
# Rules:
#   - workflow_dispatch is only allowed from the master branch.
#   - push releases must be tags named vX.Y.Z whose version matches
#     [package].version in Cargo.toml (the first `version = "..."` line).
set -euo pipefail

if [[ $# -lt 3 || $# -gt 4 ]]; then
  echo "usage: $0 <event_name> <ref_type> <ref_name> [Cargo.toml]" >&2
  exit 2
fi

event_name="$1"
ref_type="$2"
ref_name="$3"
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cargo_toml="${4:-$script_dir/../Cargo.toml}"

if [[ ! -f "$cargo_toml" ]]; then
  echo "error: Cargo.toml not found: $cargo_toml" >&2
  exit 2
fi

cargo_version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$cargo_toml" | head -n 1)"
if [[ -z "$cargo_version" ]]; then
  echo "error: could not read [package] version from $cargo_toml" >&2
  exit 2
fi

case "$event_name" in
  workflow_dispatch)
    if [[ "$ref_type" != "branch" || "$ref_name" != "master" ]]; then
      echo "error: workflow_dispatch is only allowed from the master branch (got $ref_type '$ref_name')" >&2
      exit 1
    fi
    echo "ok: manual release from master (Cargo.toml version $cargo_version)"
    ;;
  push)
    if [[ "$ref_type" != "tag" ]]; then
      echo "error: push-triggered releases require a tag ref (got $ref_type '$ref_name')" >&2
      exit 1
    fi
    if [[ ! "$ref_name" =~ ^v([0-9]+)\.([0-9]+)\.([0-9]+)$ ]]; then
      echo "error: release tag '$ref_name' must match vX.Y.Z" >&2
      exit 1
    fi
    tag_version="${BASH_REMATCH[1]}.${BASH_REMATCH[2]}.${BASH_REMATCH[3]}"
    if [[ "$tag_version" != "$cargo_version" ]]; then
      echo "error: release tag '$ref_name' does not match Cargo.toml version $cargo_version" >&2
      exit 1
    fi
    echo "ok: tag $ref_name matches Cargo.toml version $cargo_version"
    ;;
  *)
    echo "error: unsupported release event '$event_name'" >&2
    exit 1
    ;;
esac
