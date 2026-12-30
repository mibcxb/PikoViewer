#!/usr/bin/env bash
# Fail when git-tracked files look like secrets (filename or content).
#
# Usage: scripts/check-sensitive-files.sh [repo-root]
#
# Filename patterns: *.pfx, *.p12, *.pem, *.key, *.ppk, *.jks, *.keystore, *.p8,
# anything under keys/, .env / .env.* (templates ending in .example/.sample/.template
# are allowed), and id_rsa*/id_ed25519*/id_ecdsa*/id_dsa* (only the exact matching
# id_rsa.pub/id_ed25519.pub/id_ecdsa.pub/id_dsa.pub public keys are allowed).
# Content pattern: any tracked text file containing a PEM private key header
# ("-----BEGIN ... PRIVATE KEY-----"), a PGP private key block header, or an
# RFC4716 SSH2 private key header ("---- BEGIN SSH2 ... PRIVATE KEY ----").
set -euo pipefail

if [[ $# -gt 1 ]]; then
  echo "usage: $0 [repo-root]" >&2
  exit 2
fi

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="${1:-$script_dir/..}"
if ! git -C "$root" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "error: $root is not a git work tree" >&2
  exit 2
fi

pem_header_re='-----BEGIN (PGP PRIVATE KEY BLOCK|([A-Z0-9 ]+ )?PRIVATE KEY)-----|---- BEGIN SSH2 (ENCRYPTED )?PRIVATE KEY ----'

bad=0
checked=0
while IFS= read -r path; do
  [[ -n "$path" ]] || continue
  checked=$((checked + 1))
  lower="$(printf '%s' "$path" | tr '[:upper:]' '[:lower:]')"
  base="${lower##*/}"
  hit=""
  case "$lower" in
    *.pfx|*.p12|*.pem|*.key)
      hit="certificate or private key extension"
      ;;
    *.ppk|*.jks|*.keystore|*.p8)
      hit="credential or keystore extension"
      ;;
    keys/*|*/keys/*)
      hit="keys/ directory"
      ;;
  esac
  if [[ -z "$hit" ]]; then
    case "$base" in
      .env)
        hit=".env file"
        ;;
      .env.*)
        case "$base" in
          *.example|*.sample|*.template) ;;
          *) hit=".env file" ;;
        esac
        ;;
      id_rsa*|id_ecdsa*|id_dsa*|id_ed25519*)
        case "$base" in
          id_rsa.pub|id_ecdsa.pub|id_dsa.pub|id_ed25519.pub) ;;
          *) hit="SSH private key" ;;
        esac
        ;;
    esac
  fi
  if [[ -z "$hit" && -f "$root/$path" ]] && grep -I -q -E -- "$pem_header_re" "$root/$path"; then
    hit="private key header (PEM/PGP)"
  fi
  if [[ -n "$hit" ]]; then
    echo "ERROR: tracked sensitive file ($hit): $path" >&2
    bad=1
  fi
done < <(git -C "$root" -c core.quotepath=false ls-files)

if [[ "$bad" -ne 0 ]]; then
  echo "Sensitive file check failed." >&2
  exit 1
fi
echo "Sensitive file check passed ($checked tracked files)."
