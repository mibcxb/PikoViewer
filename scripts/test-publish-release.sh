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
  if [[ -n "${GH_STUB_VIEW_OUTPUT:-}" ]]; then
    printf '%s\n' "$GH_STUB_VIEW_OUTPUT" >&2
  fi
  exit "${GH_STUB_VIEW_EXIT:-1}"
fi
exit 0
EOF
chmod +x "$stub_dir/gh"

work="$tmp/work"
mkdir -p "$work/dist"
version="1.0.0"
zips=(
  "dist/PikoViewer-${version}-windows-x64-portable.zip"
  "dist/PikoViewer-${version}-macos-arm64.zip"
  "dist/PikoViewer-${version}-macos-x64.zip"
  "dist/PikoViewer-${version}-linux-x64.zip"
  "dist/PikoViewer-${version}-linux-arm64.zip"
)
for f in dist/PikoViewer.exe "${zips[@]}" dist/SHA256SUMS.txt LICENSE NOTICE THIRD_PARTY_NOTICES.md THIRD_PARTY_LICENSES.txt; do
  : > "$work/$f"
done

log="$tmp/gh.log"
sha="0123456789abcdef0123456789abcdef01234567"
not_found_404="HTTP 404: Not Found (https://api.github.com/repos/mibcxb/PikoViewer/releases/tags/v1.0.0)"
passed=0
failed=0

run_publish() {
  local view_exit="$1"
  local view_output="$2"
  shift 2
  : > "$log"
  set +e
  (
    cd "$work"
    PATH="$stub_dir:$PATH" GH_STUB_LOG="$log" GH_STUB_VIEW_EXIT="$view_exit" \
      GH_STUB_VIEW_OUTPUT="$view_output" bash "$publish_script" "$@"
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

contains_all_assets() {
  local text="$1"
  grep -qF "dist/PikoViewer.exe" <<<"$text" || return 1
  local z
  for z in "${zips[@]}"; do
    grep -qF "$z" <<<"$text" || return 1
  done
  grep -qF "dist/SHA256SUMS.txt" <<<"$text" || return 1
  grep -qF "LICENSE" <<<"$text" || return 1
  grep -qF "NOTICE" <<<"$text" || return 1
  grep -qF "THIRD_PARTY_NOTICES.md" <<<"$text" || return 1
  grep -qF "THIRD_PARTY_LICENSES.txt" <<<"$text" || return 1
}

# 1. Release missing (explicit HTTP 404) -> create with --target and all assets.
run_publish 1 "$not_found_404" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -eq 0 ]] \
  && grep -qF -- "release create v1.0.0 --title PikoViewer 1.0.0 --generate-notes --target $sha" <<<"$run_log" \
  && contains_all_assets "$run_log" \
  && ! grep -qF -- "--clobber" <<<"$run_log"; then ok=1; fi
check "missing release (HTTP 404) creates with --target and all assets" "$ok"

# 2. Release missing (explicit 'release not found') -> create path.
run_publish 1 "release not found" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -eq 0 ]] \
  && grep -qF -- "release create v1.0.0 --title PikoViewer 1.0.0 --generate-notes --target $sha" <<<"$run_log" \
  && contains_all_assets "$run_log"; then ok=1; fi
check "missing release ('release not found') creates with --target and all assets" "$ok"

# 3. Release exists, overwrite not allowed -> fail closed, no modifications.
run_publish 0 "" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ "$run_log" == "release view v1.0.0" ]] \
  && grep -qF "allow_overwrite_release=true" <<<"$run_output"; then ok=1; fi
check "existing release without allow-overwrite fails closed" "$ok"

# 4. Release exists, overwrite allowed -> upload --clobber, no create.
run_publish 0 "" v1.0.0 1.0.0 "$sha" true
ok=0
if [[ $run_rc -eq 0 ]] \
  && grep -qF "release view v1.0.0" <<<"$run_log" \
  && grep -qF "release upload v1.0.0 --clobber" <<<"$run_log" \
  && contains_all_assets "$run_log" \
  && ! grep -qF "release create" <<<"$run_log"; then ok=1; fi
check "existing release with allow-overwrite uploads with --clobber" "$ok"

# 5. Invalid target SHA -> fail before calling gh.
run_publish 1 "$not_found_404" v1.0.0 1.0.0 "not-a-sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ -z "$run_log" ]]; then ok=1; fi
check "non-SHA target is rejected before calling gh" "$ok"

# 6. Missing asset -> fail before calling gh.
rm -f "$work/dist/SHA256SUMS.txt"
run_publish 1 "$not_found_404" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ -z "$run_log" ]] && grep -qF "missing release asset" <<<"$run_output"; then ok=1; fi
check "missing asset fails closed before calling gh" "$ok"
: > "$work/dist/SHA256SUMS.txt"

# 7. view fails with HTTP 502 -> fail closed with diagnostics, no create/upload.
run_publish 1 "gh: HTTP 502: Bad Gateway (https://api.github.com/repos/mibcxb/PikoViewer/releases/tags/v1.0.0)" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ "$run_log" == "release view v1.0.0" ]] \
  && grep -qF "HTTP 502" <<<"$run_output" \
  && grep -qF "refusing to create or upload" <<<"$run_output"; then ok=1; fi
check "gh release view HTTP 502 fails closed without create/upload" "$ok"

# 8. view times out -> fail closed with diagnostics, no create/upload.
run_publish 1 "Post \"https://api.github.com/repos/mibcxb/PikoViewer/releases\": context deadline exceeded (Client.Timeout exceeded while awaiting headers)" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ "$run_log" == "release view v1.0.0" ]] \
  && grep -qF "Client.Timeout" <<<"$run_output" \
  && grep -qF "refusing to create or upload" <<<"$run_output"; then ok=1; fi
check "gh release view timeout fails closed without create/upload" "$ok"

# 9. view fails with permission error -> fail closed with diagnostics, no create/upload.
run_publish 1 "gh: HTTP 403: Resource not accessible by integration (https://api.github.com/repos/mibcxb/PikoViewer/releases/tags/v1.0.0)" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ "$run_log" == "release view v1.0.0" ]] \
  && grep -qF "HTTP 403" <<<"$run_output" \
  && grep -qF "refusing to create or upload" <<<"$run_output"; then ok=1; fi
check "gh release view permission error fails closed without create/upload" "$ok"

# 10. view fails silently (non-zero, no diagnostic output) -> fail closed.
run_publish 1 "" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ "$run_log" == "release view v1.0.0" ]] \
  && grep -qF "gh output: (empty)" <<<"$run_output"; then ok=1; fi
check "gh release view generic failure fails closed without create/upload" "$ok"

# 11. Fewer than 5 platform zips -> fail before calling gh.
mv "$work/dist/PikoViewer-${version}-windows-x64-portable.zip" "$tmp/removed.zip"
run_publish 1 "$not_found_404" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ -z "$run_log" ]] && grep -qF "expected exactly 5 platform zip assets" <<<"$run_output"; then ok=1; fi
check "fewer than 5 platform zips fails closed before calling gh" "$ok"
mv "$tmp/removed.zip" "$work/dist/PikoViewer-${version}-windows-x64-portable.zip"

# 12. Extra zip (6) -> fail before calling gh.
: > "$work/dist/PikoViewer-${version}-extra.zip"
run_publish 1 "$not_found_404" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ -z "$run_log" ]] && grep -qF "expected exactly 5 platform zip assets" <<<"$run_output"; then ok=1; fi
check "extra zip (6 total) fails closed before calling gh" "$ok"
rm -f "$work/dist/PikoViewer-${version}-extra.zip"

# 13. Wrong platform zip name (still 5 zips) -> fail before calling gh.
mv "$work/dist/PikoViewer-${version}-windows-x64-portable.zip" "$tmp/removed.zip"
: > "$work/dist/PikoViewer-${version}-windows-x64.zip"
run_publish 1 "$not_found_404" v1.0.0 1.0.0 "$sha" false
ok=0
if [[ $run_rc -ne 0 ]] && [[ -z "$run_log" ]] && grep -qF "missing release asset" <<<"$run_output"; then ok=1; fi
check "wrong platform zip name fails closed before calling gh" "$ok"
rm -f "$work/dist/PikoViewer-${version}-windows-x64.zip"
mv "$tmp/removed.zip" "$work/dist/PikoViewer-${version}-windows-x64-portable.zip"

echo ""
echo "publish-release test summary: $passed passed, $failed failed"
if [[ $failed -ne 0 ]]; then
  exit 1
fi
