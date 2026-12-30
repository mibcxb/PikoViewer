#!/usr/bin/env bash
# Offline self-test for scripts/publish-release.sh using a stub `gh` on PATH.
# Never calls the real gh CLI or the network.
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
publish_script="$script_dir/publish-release.sh"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

stub_dir="$tmp/bin"
mkdir -p "$stub_dir"
cat > "$stub_dir/gh" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$GH_STUB_LOG"
if [[ "${1:-}" == "release" && "${2:-}" == "view" ]]; then
  exit "${GH_STUB_VIEW_EXIT:-1}"
fi
exit 0
EOF
chmod +x "$stub_dir/gh"

work="$tmp/work"
mkdir -p "$work/dist"
for f in \
  dist/PikoViewer.exe \
  dist/PikoViewer-1.0.0-windows-x64-portable.zip \
  dist/PikoViewer-1.0.0-macos-arm64.zip \
  dist/PikoViewer-1.0.0-macos-x64.zip \
  dist/PikoViewer-1.0.0-linux-x64.zip \
  dist/PikoViewer-1.0.0-linux-arm64.zip \
  dist/SHA256SUMS.txt \
  LICENSE NOTICE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt; do
  : > "$work/$f"
done

log="$tmp/gh.log"
sha="0123456789abcdef0123456789abcdef01234567"
passed=0
failed=0

run_publish() {
  local view_exit="$1"
  shift
  : > "$log"
  set +e
  (
    cd "$work"
    PATH="$stub_dir:$PATH" GH_STUB_LOG="$log" GH_STUB_VIEW_EXIT="$view_exit" \
      bash "$publish_script" "$@"
  ) >"$tmp/output.txt" 2>&1
  run_rc=$?
  set -e
  run_log="$(cat "$log")"
  run_output="$(cat "$tmp/output.txt")"
}

check() {
  local name="$1" cond="$2"
  if [[ "$cond" == "1" ]]; then
    passed=$((passed + 1))
    echo "PASS  $name"
  else
    failed=$((failed + 1))
    echo "FAIL  $name"
    echo "--- output ---"
    echo "$run_output"
    echo "--- gh calls ---"
    echo "$run_log"
  fi
}

# 1. Release missing -> create with --target and no --clobber.
run_publish 1 v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -eq 0 ]] && grep -qF -- "release create v1.0.0 --title PikoViewer 1.0.0 --generate-notes --target $sha" <<<"$run_log" \
  && grep -qF "dist/PikoViewer-1.0.0-windows-x64-portable.zip" <<<"$run_log" \
  && grep -qF "dist/SHA256SUMS.txt" <<<"$run_log" \
  && ! grep -qF -- "--clobber" <<<"$run_log"; then ok=1; fi
check "missing release creates with --target and all assets" "$ok"

# 2. Release exists, overwrite not allowed -> fail closed, no modifications.
run_publish 0 v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ "$run_log" == "release view v1.0.0" ]] \
  && grep -qF "allow_overwrite_release=true" <<<"$run_output"; then ok=1; fi
check "existing release without allow-overwrite fails closed" "$ok"

# 3. Release exists, overwrite allowed -> upload --clobber, no create.
run_publish 0 v1.0.0 1.0.0 "$sha" true
ok=0
if [[ $run_rc -eq 0 ]] \
  && grep -qF "release view v1.0.0" <<<"$run_log" \
  && grep -qF "release upload v1.0.0 --clobber" <<<"$run_log" \
  && ! grep -qF "release create" <<<"$run_log"; then ok=1; fi
check "existing release with allow-overwrite uploads with --clobber" "$ok"

# 4. Invalid target SHA -> fail before calling gh.
run_publish 1 v1.0.0 1.0.0 "not-a-sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ -z "$run_log" ]]; then ok=1; fi
check "non-SHA target is rejected before calling gh" "$ok"

# 5. Missing asset -> fail before calling gh.
rm -f "$work/dist/SHA256SUMS.txt"
run_publish 1 v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ -z "$run_log" ]] && grep -qF "missing release asset" <<<"$run_output"; then ok=1; fi
check "missing asset fails closed before calling gh" "$ok"

echo ""
echo "publish-release test summary: $passed passed, $failed failed"
if [[ $failed -ne 0 ]]; then
  exit 1
fi
