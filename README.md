<p align="center">
  <img src="assets/branding/logo-256.png" width="112" alt="PikoViewer logo">
</p>

<h1 align="center">微图 PikoViewer</h1>

<p align="center">
  <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://apps.mibcxb.org/PikoViewer/">Website</a> · <a href="https://apps.mibcxb.org/">Apps</a> · <a href="https://apps.mibcxb.org/donate/">Support</a> · <a href="https://github.com/mibcxb/PikoViewer">GitHub</a> · <a href="https://github.com/mibcxb/PikoViewer/releases">Releases</a>
</p>

<p align="center">A minimal, cross-platform image browser and viewer built with Rust + egui. Browse local folders, archives and remote shares (SMB/Samba, WebDAV, SFTP); inspect images, GIFs and videos in a focused dark canvas.</p>

## Brand & Icon

<p align="center">
  <img src="assets/branding/logo-preview.png" width="760" alt="PikoViewer brand preview">
</p>

- **Mark**: a lowercase **p** that doubles as a lens/viewfinder, with a small round-eared **Pika** mascot ("小 P 鼠兔") and a tiny honey-colored spark/nose.
- **Palette**: Sunset Berry gradient `#321533 → #8B2B5B → #D95F6A`, cream `#FFF7ED`, peach inner ears `#F4B8A4`, honey nose `#FFD166`.
- **Assets**: `assets/branding/logo-mark.svg` (embedded into the app for window/taskbar icons and the About dialog), `logo-512.png`, `logo-256.png`, `logo-preview.png`, and `pikoviewer.ico` for the Windows executable.
- **UI language**: built-in Simplified Chinese (`zh-CN`) and English (`en`), follows the system locale by default and can be switched in Settings; custom language packs can be loaded from the data folder.

## Features

### Browsing

- Local drive tree + quick access (Pictures / Desktop / Downloads / Home), lazy-loaded async directory tree, folder preview panel.
- Async scanning, natural / descending / type / size / time sorting with folders first, debounced and cancellable recursive search.
- Grid size presets (S / M / L), multi-select (`Ctrl`/`Shift`/`Ctrl+A`), context menu, drag-and-drop, hidden/unsupported file counter with one-click reveal.
- Favorites: star/unstar the current local folder from the toolbar `…` menu; the sidebar Favorites group navigates on click and supports right-click removal.
- Local file management: New Folder (`Ctrl+Shift+N` or `…` menu); in-app copy/cut/paste (`Ctrl+C/X/V`, local files/folders only, paste into the current folder with Skip conflicts / Overwrite / Cancel on name clashes).
- Batch rename: open from the context menu / `…` menu or press `F2` with multiple selected local files; template placeholders `{name}`, `{n}`, `{n:N}` keep the original extension, with live preview, cross-platform invalid/reserved-name validation, two-phase swap/cycle handling and rollback.
- Light / dark / system theme; bundled Sarasa Gothic SC subset (OFL 1.1) for crisp CJK text and adjustable UI text size (85%–150%, default 110%); configuration and SQLite thumbnail cache follow platform conventions.

### Viewer

- Deep dark canvas with pointer-anchored zoom, drag panning, double-click Fit / 1:1, rotate (R / L), flip (H/V), fullscreen (F/F11), slideshow (Space) and info/EXIF overlay (I).
- Info panel includes an RGB / luma histogram for static images; fullscreen can show a file info overlay (on by default, hidden while the info panel is open); slideshow supports random order and a fade-in transition.
- Configurable wheel behavior: zoom (default) or turn pages (`Ctrl+wheel` still zooms); shortcuts include `Home/End`, `PgUp/PgDn`, `Alt+←/→` sibling folders, `A` actual pixels, `B` fit to window, `L` rotate counterclockwise, and `E` open with external editor.
- External editors: add one or more "name + command + argument template" entries in Settings (placeholders `{path}`, `{name}`, `{dir}`; empty arguments pass the file path automatically); `E` in the viewer uses the first entry and the context menu can pick any configured editor for local files.
- Image comparison: select 2–4 still images and press `P` or use the context/`…` menu for a 2-column grid of 900px previews with shared zoom/pan and failed-cell placeholders.
- Magnifier and region zoom: hold the left mouse button when a still image fits the canvas for a ~2.5× source-pixel loupe; `Ctrl/Cmd+drag` zooms to the selected region.
- Export and resize: use the viewer `Export` menu / `S` or the context menu `Save As…` / `Resize…` for JPEG (with quality) / PNG / BMP / TIFF, optional current rotation/flip, pixel-based aspect-preserving resize and resampling filters; exports keep pixels only (no metadata), never overwrite the source, and require a second confirmation to overwrite other targets.
- Crop: enter crop mode from the viewer `X` shortcut or Export menu; free / 1:1 / 4:3 / 3:2 / 16:9 aspects, drag a region then `Crop and Save…` to open the export dialog; crop coordinates follow the current displayed orientation.
- Contact sheet: use the context / `…` menu `Export Contact Sheet…` for one white-background JPEG/PNG sheet with configurable columns, thumbnail width, gap and optional filenames (bundled font; rare glyphs missing from the subset may be skipped).
- Fixed top filmstrip and bottom toolbar, virtualized thumbnails, EXIF orientation handling, retry on decode failure.
- Large images use overview texture + on-demand 1024px tiles with LRU caching; the magnifier and region zoom sample the overview texture, so detail is limited to overview resolution.
- Formats: JPG, PNG, APNG (first-frame hint), GIF, BMP, WebP (animated hint), TIFF (multi-page hint), ICO, SVG (resvg), plus FFmpeg video.
- GIF animation plays on the same canvas with zoom/pan/rotate/flip.
- Video: FFmpeg video frames + cpal PCM audio output, play/pause, seek, mute and volume (persisted); audio playback clock drives frame pacing and falls back to wall clock when unavailable.
- Archives: browse ZIP / 7z and tar family (`.tar`, `.tar.gz`/`.tgz`, `.tar.bz2`/`.tbz2`, `.tar.xz`/`.txz`) entries, nested archives, copy images out of archives, GIF playback inside archives, UTF-8 / GBK / CP437 ZIP filename decoding, read size limits, clear errors for encrypted/corrupt packages. Virtual archive paths use an unambiguous internal separator (displayed as `archive!/inner`), so file or entry names containing `!/` no longer confuse parsing.

### Remote Connections (SMB / WebDAV / SFTP)

- Unified remote layer (`src/remote.rs`) dispatches directory listing, metadata, reads, materialization and path helpers across protocols; each saved/connected path is an independent **tree root parallel to "This PC"**, not nested under a group. Disconnected roots are still visible; clicking one connects in the background and opens it.
- Dedicated settings section with a protocol selector to add multiple paths: **SMB** (host, share, optional subdirectory, guest/anonymous or domain/username/password), **WebDAV** (HTTP/HTTPS URL, optional subdirectory, optional username/password, anonymous allowed, optional self-signed TLS opt-in), and **SFTP** (host, port, remote directory, username, password or private key file; encrypted key passphrase uses the password field).
- Connected/saved path management: connect, disconnect, delete (deleting a connected path disconnects first).
- Remote browsing: lazy directory tree, sorting, thumbnails, preview panel, full/tiled image viewing, rotation/flip, EXIF/dimensions, GIF playback, copy image/path.
- Remote video is downloaded to the local cache on demand and then played with FFmpeg.
- Saved passwords are stored in the OS credential store (Windows Credential Manager, macOS Keychain, Linux Secret Service) via `keyring`; `settings.json` only keeps a `password_saved` flag. Deleting a saved path also deletes its stored password. Legacy plaintext passwords from older `settings.json` files are migrated automatically on startup.
- Limitations: remote archives are not browsed directly; recursive search and mtime watching are disabled for remote directories; passwords stored in the OS credential store are machine/user-bound, so portable copies on another machine need the password re-entered. SFTP verifies and learns host keys in the current user's `~/.ssh/known_hosts` (TOFU on first connect); a changed or mismatched key (including a different algorithm) is rejected. Portable mode still uses the user's home known_hosts. WebDAV over plain HTTP sends credentials unencrypted, so prefer HTTPS.

### Localization & Portable Mode

- Built-in UI locales: **简体中文 (`zh-CN`)** and **English (`en`)**. On startup the app follows the OS locale (`GetUserDefaultLocaleName` on Windows, `LC_ALL` / `LANG` on Unix, `AppleLocale` fallback on macOS). Settings → Appearance lets you pick a language or "Follow system".
- **Custom language packs**: put JSON files in `<data dir>/lang/` (open it from Settings → "Open language folder"). The schema matches winapp-updater:

```json
{
  "schema_version": 1,
  "code": "ja",
  "name": "日本語",
  "base": "en",
  "translations": {
    "设置": "設定",
    "打开": "開く"
  }
}
```

Missing entries fall back to `base` (default `en`), then to the Chinese source string. Packs are loaded on startup; files are limited to 256 KB and 4,000 entries. Right-to-left layouts may not render correctly in egui.
- **Portable / no-install**: PikoViewer is a single executable with no installer. Standard mode stores data in the platform app-data directories. For fully portable use, place an empty `portable.flag` file next to `PikoViewer.exe` (for example in an extracted release folder): settings are stored in `<exe dir>/data/settings.json`, cache files in `<exe dir>/data/cache/` (thumbnail DB, remote download cache), and language packs in `<exe dir>/data/lang/`. Copy the folder (and optionally FFmpeg) to carry settings and caches on a USB drive; no registry or system-wide changes are made. Settings → Storage shows "Portable mode" and the actual data paths.

### Settings & Persistence

- Dedicated settings page (not a modal): interface language, UI font (built-in Sarasa subset / system default / custom `.ttf` or `.otf` files from the data folder `fonts/`, applied immediately), UI text size (85%–150%, default 110%, applied immediately), theme, grid size, preview panel, unsupported files, default sort, recursive search, restore last folder, delete confirmation, filmstrip visibility, fullscreen info overlay, wheel behavior, slideshow interval and random order, video volume/mute, external editors, remote connections, cache clearing, config/cache path display, run mode (standard / portable) and language/font folder access.
- Custom fonts are read from `<config data dir>/fonts/` (standard mode: `%APPDATA%\PikoViewer\fonts\` on Windows etc.; portable mode: `<exe dir>/data/fonts/`). Missing or damaged custom fonts keep the saved selection, fall back to the built-in subset, and show a warning in Settings; missing glyphs fall back through built-in subset → system CJK fonts.
- Settings are debounced-saved within 2 seconds of changes and on exit; window size/position are restored and clamped to the virtual desktop where supported.
- Data directories: Windows `%APPDATA%\PikoViewer`; macOS `~/Library/Application Support/PikoViewer` and `~/Library/Caches/PikoViewer`; Linux `$XDG_CONFIG_HOME/PikoViewer` (default `~/.config`) and `$XDG_CACHE_HOME/PikoViewer` (default `~/.cache`). First launch migrates data from the old `rImageViewer` folder when present. In portable mode these are replaced by `<exe dir>/data` and `<exe dir>/data/cache`.

## Build & Run

Prerequisites: Rust **1.95+** (edition 2024; verified with Rust 1.97.1–1.100.1) and the platform dependencies listed in [docs/CROSS_PLATFORM.md](docs/CROSS_PLATFORM.md). FFmpeg is optional and only needed for video/audio. Detailed per-platform build, smoke and troubleshooting steps are in [docs/CROSS_PLATFORM.md §3](docs/CROSS_PLATFORM.md).

```bash
# Install Rust stable (if needed; Windows use rustup-init.exe)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
source "$HOME/.cargo/env"
rustup component add rustfmt clippy

# Debug build / release build (LTO)
cargo build
cargo build --release

# Run with a starting folder
cargo run --release -- "D:/Pictures"

# Enable debug logging (%TEMP%/PikoViewer_debug.log on Windows)
cargo run --release -- --debug "D:/Pictures"
```

Platform prerequisites at a glance:

- **Windows (MSVC, verified)**: Visual Studio Build Tools with "Desktop development with C++" (MSVC linker + Windows SDK); `rustup default stable-x86_64-pc-windows-msvc`; output `target\release\PikoViewer.exe`.
- **macOS (Apple Silicon verified)**: `xcode-select --install`; if `coreaudio-sys` cannot find libclang, `brew install llvm` and set `LIBCLANG_PATH="$(brew --prefix llvm)/lib"`; output `target/release/PikoViewer`.
- **Linux (Ubuntu 24.04 x86_64 verified)**: `sudo apt-get install -y build-essential pkg-config libasound2-dev libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libfontconfig1-dev fontconfig fonts-noto-cjk`; output `target/release/PikoViewer`. Fedora/Arch commands and headless Xvfb smoke instructions are in [docs/CROSS_PLATFORM.md](docs/CROSS_PLATFORM.md).

Release output is a single executable (`target\release\PikoViewer.exe` on Windows, `target/release/PikoViewer` on macOS/Linux). FFmpeg is runtime-only and optional.

### Publishing Downloads

**Release status (2026-12-30):** the crate version is `1.0.0`, but the `v1.0.0` git tag and GitHub Release have not been published yet (pending owner authorization; the GitHub Releases page currently lists no releases). The download page at `https://apps.mibcxb.org/PikoViewer/` currently serves 1.0.0-named artifacts dated 2026-12-23 uploaded through `scripts/deploy-download.ps1`; they are not backed by a GitHub Release, and the remaining release steps are tracked as pending in `docs/RELEASE_CHECKLIST.md`.

Web pages are maintained in the `apps.mibcxb.org` project; this repository only uploads release binaries and notices:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\deploy-download.ps1
```

The script uploads the release executable, `THIRD_PARTY_NOTICES.md`, `THIRD_PARTY_LICENSES.txt`, `LICENSE` and `NOTICE` to `/opt/winapp-updater/build/public/PikoViewer/download/` (`https://apps.mibcxb.org/PikoViewer/download/`). If `-PortableZipPath` is omitted, the newest `target/release/PikoViewer-*-portable.zip` is uploaded automatically; the newest `PikoViewer-*-macos-arm64.zip` and `PikoViewer-*-macos-x64.zip` are auto-detected too (override with `-MacArm64ZipPath` / `-MacX64ZipPath`), as are `PikoViewer-*-linux-x64.zip` and `PikoViewer-*-linux-arm64.zip` (override with `-LinuxX64ZipPath` / `-LinuxArm64ZipPath`). Use `-DryRun` to print sizes and SHA-256 without uploading. After a real upload, the script updates `PikoViewer/release.json` and regenerates `PikoViewer/index.html` in the `apps.mibcxb.org` project (`-UpdateSiteOnly` syncs metadata without uploading; `-SkipSiteUpdate` skips the sync). It never uploads HTML pages—publish pages with the apps project's `scripts/deploy-pages.ps1`.

### Video Support

Put `ffmpeg` / `ffprobe` (`ffmpeg.exe` / `ffprobe.exe` on Windows) on `PATH`, or set `FFMPEG_DIR` to a folder containing `bin/ffmpeg[.exe]` and `bin/ffprobe[.exe]`. Without FFmpeg, image/archive features are unaffected and the video area reports that FFmpeg is unavailable. With FFmpeg but no audio output device, video still plays silently.

## Testing & Checks

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The repository includes a Windows / macOS / Ubuntu GitHub Actions CI matrix (`.github/workflows/ci.yml`); the Linux job also generates an LLVM coverage report. Windows, macOS (Apple Silicon) and Ubuntu 24.04 x86_64 have been built, tested and screenshot-smoke verified on real machines (Linux under Xvfb with software OpenGL).

The release workflow (`.github/workflows/release.yml`) runs on `v*` tags or manually via `workflow_dispatch` and builds six packages: the signed Windows x64 executable and portable zip, macOS arm64/x64 app zips (ad-hoc signed `PikoViewer.app`), and Linux x64/arm64 zips, then generates `SHA256SUMS.txt`. Manual runs publish a GitHub Release only when the `publish_release` input is enabled; tag pushes publish automatically. A release is created at the triggering commit (`--target`); if the release already exists the workflow fails unless a manual run explicitly sets `allow_overwrite_release=true`. The overwrite path only replaces the existing release's assets via `gh release upload --clobber`; it does not change the release's tag target or release notes. Windows signing uses the repository secrets `WINDOWS_CERT_PFX_BASE64` and `WINDOWS_CERT_PASSWORD`, and pins the expected signing certificate through the public repository variable `WINDOWS_CERT_THUMBPRINT` (the workflow fails closed if it is missing, malformed, or does not match the imported certificate).

**Windows signing status (transitional):** the Windows executable is currently signed with a self-signed publisher certificate and verified with `-AllowSelfSigned`, so Windows does not trust it by default and other computers may show an unknown publisher / SmartScreen warning. Moving to a publicly trusted CA certificate with strict certificate-chain and timestamp verification (P1b) is pending owner decision; until then this remains a transitional setup and is not claimed to be trusted by Windows.

### Smoke Screenshot Mode (Developer)

The app waits for scans/thumbs/decoding to settle, saves a screenshot, and exits:

```bash
PikoViewer.exe --smoke-screenshot out-browse.png "D:/Pictures"
PikoViewer.exe --smoke-screenshot out-single.png --smoke-single "D:/Pictures"
PikoViewer.exe --smoke-screenshot out-large.png --smoke-single --smoke-zoom 6 "D:/Pictures"
PikoViewer.exe --smoke-screenshot out-large-rot.png --smoke-single --smoke-zoom 6 --smoke-rotate 1 --smoke-flip-h "D:/Pictures"
PikoViewer.exe --smoke-screenshot out-archive.png --smoke-archive "D:/Pictures"
PikoViewer.exe --smoke-screenshot out-settings.png --smoke-settings "D:/Pictures"
PikoViewer.exe --smoke-screenshot out-settings-smb.png --smoke-settings-smb "D:/Pictures"
PikoViewer.exe --smoke-screenshot out-about.png --smoke-about "D:/Pictures"
```

Additional flags: `--smoke-scale <f32>` (e.g. `1.5` for DPI simulation), `--smoke-width <px>` / `--smoke-height <px>` (responsive window-size checks), `--smoke-help`, `--smoke-select-first`, `--smoke-flip-v`, `--smoke-batch-rename`, `--smoke-compare`, `--smoke-crop`, `--smoke-export`, `--smoke-contact-sheet`, `--debug`.

## Project Structure

```text
src/
  main.rs        Entry point, UI orchestration, worker scheduling
  paths.rs       Virtual archive paths, unified local/remote file helpers, app data dirs & migration
  remote.rs      Unified remote filesystem facade, connection enum, shared caches
  smb.rs         Pure-Rust SMB/Samba client, connection/root management, remote caches
  webdav.rs      WebDAV client (PROPFIND/GET), URL/path mapping and caches
  sftp.rs        SFTP client (russh/russh-sftp), connection/session and path mapping
  secrets.rs     OS credential store wrapper for saved remote passwords
  model.rs       Sort/grid types and worker messages
  archive.rs     ZIP / 7z / tar family reading and directory listing
  decode.rs      Thumbnail/preview/full decode, dimension limits, SVG rendering, EXIF
  thumbnail.rs   SQLite thumbnail cache + decode workers
  tile.rs        Large-image tile service (overview + 1024px LRU tiles)
  config.rs      Settings persistence (window, theme, video, remote saved paths, locale)
  i18n.rs        Runtime localization, system locale detection, custom language packs
  platform.rs    Trash, clipboard, wallpaper, default apps, external editors, virtual screen bounds
  file_ops.rs    Local new folder, paste planning and copy/move execution
  batch_rename.rs Batch rename template, validation and two-phase executor
  export.rs      Export transforms/crop/resize/encode, safe writer and worker
  contact_sheet.rs Contact sheet layout, font rendering and task execution
  fs_scan.rs     Async scanning, search, sorting
  media/         Media extension detection, GIF, FFmpeg video, cpal audio
  ui/            Fonts/theme/icons; viewer.rs, browse.rs, tree.rs, settings.rs
assets/
  icons/         Embedded SVG UI icons
  branding/      PikoViewer logo source, PNG exports, ICO, preview sheet
locales/         Built-in UI locale data (en.json)
docs/            Cross-platform notes and historical design notes
scripts/         notice/font tools and download deployment script
```

## Known Limitations

- Videos inside archives are not supported; encrypted archives are rejected. GIF entries in archives are supported.
- Compressed tar archives (`.tar.gz`, `.tar.bz2`, `.tar.xz`) have no random access: listing or reading an entry scans from the beginning of the stream.
- 7z solid blocks cache only the most recently decoded entry; other entries re-decode from the block start.
- HEIC / AVIF / RAW are not supported yet.
- Favorites, New Folder, in-app copy/cut/paste, external editors and sibling-folder jumps are local-only; the in-app file clipboard lives only for the current session and does not write to the OS file clipboard; the histogram is shown for static images only (large images use the overview approximation).
- Remote archives/recursive search/auto-watching are not implemented for SMB/WebDAV/SFTP; remote video requires downloading to cache first. SFTP host keys use the current user's `~/.ssh/known_hosts` with TOFU on first connect; mismatched keys are rejected. On Linux without a Secret Service daemon (e.g. minimal window managers), saving remote passwords is unavailable.
- Built-in UI translations cover Simplified Chinese and English; other languages require custom language packs, and right-to-left text is not fully supported. macOS arm64 and Linux x86_64 have been smoke-tested on real hardware (Linux headless via Xvfb); real desktop clipboard/wallpaper/IME and real remote-server behavior still need manual verification on each OS.
- Windows release executables are currently signed with a self-signed publisher certificate and verified with `-AllowSelfSigned` as a transitional measure; the certificate is not trusted by Windows, so other computers may show an unknown publisher / SmartScreen warning. Public CA signing and stricter verification (P1b) are pending owner decision.

## Debugging

- `--debug` writes `%TEMP%/PikoViewer_debug.log` (or the OS temp directory on other platforms).
- Worker-thread panics are always logged, even without `--debug`.

## License & Third-Party Compliance

PikoViewer is licensed under the **Apache License 2.0** (see [LICENSE](LICENSE) and [NOTICE](NOTICE)).

Third-party Rust crates are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), with the complete license and notice texts collected in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

- `THIRD_PARTY_NOTICES.md` covers all **670** third-party packages resolved in `Cargo.lock` (including build, dev and platform-specific dependencies), with declared and elected licenses. PikoViewer itself is excluded from that count; `Cargo.lock` lists 671 packages including `pikoviewer`.
- Where a crate offers multiple options (`OR`), PikoViewer elects permissive options (MIT / Apache-2.0 / BSD / BSL / ISC / Zlib / bzip2-1.0.6); GPL/LGPL alternatives are not elected.
- Bundled `epaint_default_fonts` fonts retain their OFL-1.1 and Ubuntu Font Licence notices; the bundled UI font is an OFL-1.1 subset of Sarasa Gothic SC Regular (internally renamed `PikoViewer UI`, covering GB2312 and current UI strings; rare glyphs fall back to system CJK fonts). Additional notice files (for example `cfg_aliases`, `crossbeam-channel`, `normpath`) are included in the bundle.
- **FFmpeg / ffprobe** are optional external executables, not bundled or linked; users install them separately under their own license.
- SQLite (via `rusqlite` / `libsqlite3-sys` bundled) is in the public domain; the Rust bindings are MIT licensed.
- Regenerate the notices after dependency updates with:

```bash
python scripts/generate_third_party_notices.py
```

To regenerate the bundled Sarasa subset (requires `fonttools`):

```bash
python scripts/subset_sarasa_font.py assets/fonts/SarasaGothicSC-Regular.ttf assets/fonts/SarasaGothicSC-Regular-Subset.ttf
```

When distributing binary releases, include `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md`, and `THIRD_PARTY_LICENSES.txt` alongside the executable.

## Support

If this tool saves you time, you can voluntarily support maintenance via WeChat Pay, Alipay or PayPal. Donations do not unlock features or affect usage.

<https://apps.mibcxb.org/donate/>
