# Third-Party Notices

PikoViewer (微图) is licensed under the **Apache License 2.0**. This file lists third-party Rust crates and bundled assets used by PikoViewer and the license texts that apply to them.

The inventory is generated from `Cargo.lock` (including build, development and cross-platform dependencies). For crates that offer a choice of licenses (`OR`), PikoViewer uses the permissive option(s) listed under **Selected licenses** below; GPL/LGPL alternatives are not elected. All full license and notice texts are bundled in [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt).

- Third-party packages: **542**
- Unique license/notice texts: **267**
- Packages with generated canonical fallback text: **67** (published crates that omit license files)

Selected license summary:

| Selected license | Packages |
|---|---:|
| MIT | 500 |
| Apache-2.0 | 26 |
| Unicode-3.0 | 6 |
| BSD-3-Clause | 4 |
| BSD-2-Clause | 3 |
| Zlib | 3 |
| BSL-1.0 | 2 |
| ISC | 1 |
| OFL-1.1 | 1 |
| Ubuntu-font-1.0 | 1 |
| bzip2-1.0.6 | 1 |

## Direct dependencies

| Crate | Version | Purpose | Declared license | Selected license(s) | License texts |
|---|---|---|---|---|---|
| [ab_glyph](https://github.com/alexheretic/ab-glyph) | 0.2.32 | Font loading and glyph rasterization | `Apache-2.0` | Apache-2.0 | L0001 |
| [arboard](https://github.com/1Password/arboard) | 3.7.0 | Clipboard image/text integration | `MIT OR Apache-2.0` | MIT | L0046 |
| [bzip2](https://github.com/trifectatechfoundation/bzip2-rs) | 0.6.1 | Pure-Rust bzip2 decompression for tar.bz2 | `MIT OR Apache-2.0` | MIT | L0063 |
| [cpal](https://github.com/rustaudio/cpal) | 0.15.3 | Cross-platform audio output | `Apache-2.0` | Apache-2.0 | L0003 |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.16 | Worker/channel communication | `MIT OR Apache-2.0` | MIT | L0086, L0014 |
| [dunce](https://gitlab.com/kornelski/dunce) | 1.0.5 | Windows path canonicalization | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0005 |
| [eframe](https://github.com/emilk/egui/tree/main/crates/eframe) | 0.38.0 | Application window and eframe runtime | `MIT OR Apache-2.0` | MIT | L0103 |
| [egui](https://github.com/emilk/egui) | 0.38.0 | Immediate-mode GUI framework | `MIT OR Apache-2.0` | MIT | L0103 |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | 0.8.44 | Legacy ZIP filename decoding (GBK/CP949 etc.) | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | MIT, BSD-3-Clause | L0105, L0023 |
| [flate2](https://github.com/rust-lang/flate2-rs) | 1.1.9 | Pure-Rust gzip decompression for tar.gz | `MIT OR Apache-2.0` | MIT | L0119 |
| [image](https://github.com/image-rs/image) | 0.25.10 | Image decoding and encoding | `MIT OR Apache-2.0` | MIT | L0115 |
| [kamadak-exif](https://github.com/kamadak/exif-rs) | 0.6.2 | EXIF metadata parsing | `BSD-2-Clause` | BSD-2-Clause | L0020 |
| [keyring](https://github.com/open-source-cooperative/keyring-rs) | 4.2.0 | Direct dependency | `MIT OR Apache-2.0` | MIT | L0044 |
| [lzma-rust2](https://github.com/hasenbanck/lzma-rust2/) | 0.26.1 | Pure-Rust xz decompression for tar.xz | `Apache-2.0` | Apache-2.0 | L0003 |
| [opener](https://github.com/Seeker14491/opener) | 0.8.5 | Open files/URLs with default applications | `MIT OR Apache-2.0` | MIT | L0042, L0183 |
| [resvg](https://github.com/linebender/resvg) | 0.50.0 | SVG rendering and icon rasterization | `Apache-2.0 OR MIT` | MIT | L0200 |
| [rusqlite](https://github.com/rusqlite/rusqlite) | 0.31.0 | SQLite thumbnail cache | `MIT` | MIT | L0146 |
| [serde](https://github.com/serde-rs/serde) | 1.0.229 | Settings/JSON serialization | `MIT OR Apache-2.0` | MIT | L0034 |
| [serde_json](https://github.com/serde-rs/json) | 1.0.157 | Settings and ffprobe JSON parsing | `MIT OR Apache-2.0` | MIT | L0034 |
| [sevenz-rust](https://github.com/dyz1990/sevenz-rust) | 0.6.1 | 7z archive reading | `Apache-2.0` | Apache-2.0 | L0003 |
| [sha2](https://github.com/RustCrypto/hashes) | 0.10.9 | Path/cache hashing | `MIT OR Apache-2.0` | MIT | L0208 |
| [smb2](https://github.com/vdavid/smb2) | 0.44.0 | Pure-Rust SMB2/3 client | `MIT OR Apache-2.0` | MIT | L0216 |
| [tar](https://github.com/composefs/tar-rs) | 0.4.47 | tar archive reading | `MIT OR Apache-2.0` | MIT | L0223 |
| [tempfile](https://github.com/Stebalien/tempfile) | 3.27.0 | Temporary files in tests (dev dependency) | `MIT OR Apache-2.0` | MIT | L0224 |
| [tokio](https://github.com/tokio-rs/tokio) | 1.54.2 | Async runtime for SMB I/O | `MIT` | MIT | L0227 |
| [trash](https://github.com/Byron/trash-rs) | 5.4.2 | Move files to the system trash | `MIT` | MIT | L0229 |
| [walkdir](https://github.com/BurntSushi/walkdir) | 2.5.0 | Recursive directory search | `Unlicense/MIT` | MIT | L0029, L0039 |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61.2 | Windows platform APIs | `MIT OR Apache-2.0` | MIT | L0245 |
| [winresource](https://github.com/BenjaminRi/winresource) | 0.1.34 | Windows executable icon embedding (build script) | `MIT` | MIT | L0247 |
| [zip](https://github.com/zip-rs/zip2.git) | 2.4.2 | ZIP archive reading | `MIT` | MIT | L0258 |

## Runtime / bundled external components

- **FFmpeg / ffprobe** are optional external executables invoked at runtime for video/audio decoding; they are not bundled or linked into PikoViewer. Users install FFmpeg separately under its own license (LGPL/GPL depending on the build).
- **SQLite** is embedded through `rusqlite` / `libsqlite3-sys` (`bundled` feature). SQLite is in the public domain; the Rust bindings are MIT licensed (see inventory).
- **Bundled fonts in `epaint_default_fonts`** (Hack, Ubuntu Light, and optional icon/emoji fonts) retain their OFL-1.1 / Ubuntu Font Licence texts, included below and in `THIRD_PARTY_LICENSES.txt`.
- **PikoViewer UI (Sarasa Gothic SC Regular subset)** is bundled at `assets/fonts/SarasaGothicSC-Regular-Subset.ttf` under `OFL-1.1`; see [L0261] in `THIRD_PARTY_LICENSES.txt`.

## All third-party packages

| Package | Version | Declared license | Selected license(s) | License texts |
|---|---|---|---|---|
| ab_glyph | 0.2.32 | `Apache-2.0` | Apache-2.0 | L0001 |
| ab_glyph_rasterizer | 0.1.10 | `Apache-2.0` | Apache-2.0 | L0001 |
| accesskit | 0.25.2 | `MIT OR Apache-2.0` | MIT | L0033 |
| accesskit_atspi_common | 0.21.2 | `MIT OR Apache-2.0` | MIT | L0033 |
| accesskit_consumer | 0.39.3 | `MIT OR Apache-2.0` | MIT | L0033 |
| accesskit_ios | 0.3.0 | `MIT OR Apache-2.0` | MIT | L0033 |
| accesskit_macos | 0.27.3 | `MIT OR Apache-2.0` | MIT | L0033 |
| accesskit_unix | 0.24.2 | `MIT OR Apache-2.0` | MIT | L0033 |
| accesskit_windows | 0.35.3 | `MIT OR Apache-2.0` | MIT | L0033 |
| accesskit_winit | 0.34.3 | `Apache-2.0` | Apache-2.0 | L0002 |
| adler2 | 2.0.1 | `0BSD OR MIT OR Apache-2.0` | MIT | L0034 |
| aead | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0035 |
| aes | 0.9.4 | `MIT OR Apache-2.0` | MIT | L0036 |
| aes-gcm | 0.11.1 | `Apache-2.0 OR MIT` | MIT | L0037 |
| ahash | 0.8.12 | `MIT OR Apache-2.0` | MIT | L0038 |
| aho-corasick | 1.1.5 | `Unlicense OR MIT` | MIT | L0029, L0039 |
| alsa | 0.9.1 | `Apache-2.0/MIT` | MIT | L0040 |
| alsa-sys | 0.3.1 | `MIT` | MIT | L0041 |
| android-activity | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0042 |
| android-properties | 0.2.2 | `MIT` | MIT | L0043 |
| apple-native-keyring-store | 1.0.3 | `MIT OR Apache-2.0` | MIT | L0044 |
| arbitrary | 1.4.2 | `MIT OR Apache-2.0` | MIT | L0045 |
| arboard | 3.7.0 | `MIT OR Apache-2.0` | MIT | L0046 |
| arrayref | 0.3.9 | `BSD-2-Clause` | BSD-2-Clause | L0019 |
| arrayvec | 0.7.8 | `MIT OR Apache-2.0` | MIT | L0047 |
| as-raw-xcb-connection | 1.0.1 | `MIT OR Apache-2.0` | MIT | L0048 |
| async-broadcast | 0.7.2 | `MIT OR Apache-2.0` | MIT | L0049 |
| async-channel | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| async-executor | 1.14.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| async-io | 2.6.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| async-lock | 3.4.2 | `Apache-2.0 OR MIT` | MIT | L0034 |
| async-process | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| async-recursion | 1.1.1 | `MIT OR Apache-2.0` | MIT | L0034 |
| async-signal | 0.2.14 | `Apache-2.0 OR MIT` | MIT | L0034 |
| async-task | 4.7.1 | `Apache-2.0 OR MIT` | MIT | L0034 |
| async-trait | 0.1.92 | `MIT OR Apache-2.0` | MIT | L0034 |
| atomic-waker | 1.1.2 | `Apache-2.0 OR MIT` | MIT | L0034, L0015 |
| atspi | 0.29.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| atspi-common | 0.13.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| atspi-proxies | 0.13.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| autocfg | 1.5.1 | `Apache-2.0 OR MIT` | MIT | L0051 |
| bindgen | 0.72.1 | `BSD-3-Clause` | BSD-3-Clause | L0022 |
| bit-set | 0.10.0 | `Apache-2.0 OR MIT` | MIT | L0052 |
| bit-set | 0.6.0 | `MIT/Apache-2.0` | MIT | L0053 |
| bit-vec | 0.7.0 | `MIT/Apache-2.0` | MIT | L0053 |
| bit-vec | 0.9.1 | `Apache-2.0 OR MIT` | MIT | L0053 |
| bitflags | 1.3.2 | `MIT/Apache-2.0` | MIT | L0054 |
| bitflags | 2.13.1 | `MIT OR Apache-2.0` | MIT | L0054 |
| block-buffer | 0.10.4 | `MIT OR Apache-2.0` | MIT | L0055 |
| block-buffer | 0.12.2 | `MIT OR Apache-2.0` | MIT | L0056 |
| block-padding | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0056 |
| block2 | 0.5.1 | `MIT` | MIT | L0057 |
| block2 | 0.6.2 | `MIT` | MIT | L0058 |
| blocking | 1.6.2 | `Apache-2.0 OR MIT` | MIT | L0034 |
| bstr | 1.14.0 | `MIT OR Apache-2.0` | MIT | L0059 |
| bumpalo | 3.20.3 | `MIT OR Apache-2.0` | MIT | L0060 |
| bytemuck | 1.25.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0061 |
| bytemuck_derive | 1.12.0 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0061 |
| byteorder | 1.5.0 | `Unlicense OR MIT` | MIT | L0029, L0039 |
| byteorder-lite | 0.1.0 | `Unlicense OR MIT` | MIT | L0039 |
| bytes | 1.12.1 | `MIT` | MIT | L0062 |
| bzip2 | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0063 |
| calloop | 0.13.0 | `MIT` | MIT | L0064 |
| calloop | 0.14.4 | `MIT` | MIT | L0064 |
| calloop-wayland-source | 0.3.0 | `MIT` | MIT | L0065 |
| calloop-wayland-source | 0.4.1 | `MIT` | MIT | L0065 |
| cbc | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0066 |
| cc | 1.4.3 | `MIT OR Apache-2.0` | MIT | L0067 |
| ccm | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0068 |
| cesu8 | 1.1.0 | `Apache-2.0/MIT` | MIT | L0069 |
| cexpr | 0.6.0 | `Apache-2.0/MIT` | MIT | L0070 |
| cfg-if | 1.0.4 | `MIT OR Apache-2.0` | MIT | L0067 |
| cfg_aliases | 0.2.2 | `MIT` | MIT | L0072, L0071 |
| cgl | 0.3.2 | `MIT / Apache-2.0` | MIT | L0073 |
| chrono | 0.4.45 | `MIT OR Apache-2.0` | MIT | L0016 |
| cipher | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0074 |
| clang-sys | 1.9.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| clipboard-win | 5.4.1 | `BSL-1.0` | BSL-1.0 | L0026 |
| cmac | 0.8.0 | `MIT OR Apache-2.0` | MIT | L0075 |
| cmov | 0.5.4 | `Apache-2.0 OR MIT` | MIT | L0076 |
| codespan-reporting | 0.13.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| color | 0.3.3 | `Apache-2.0 OR MIT` | MIT | L0042 |
| color_quant | 1.1.0 | `MIT` | MIT | L0077 |
| combine | 4.6.7 | `MIT` | MIT | L0078 |
| concurrent-queue | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| const-oid | 0.10.3 | `Apache-2.0 OR MIT` | MIT | L0068 |
| core-foundation | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0073 |
| core-foundation | 0.9.4 | `MIT OR Apache-2.0` | MIT | L0073 |
| core-foundation-sys | 0.8.7 | `MIT OR Apache-2.0` | MIT | L0073 |
| core-graphics | 0.23.2 | `MIT OR Apache-2.0` | MIT | L0073 |
| core-graphics-types | 0.1.3 | `MIT OR Apache-2.0` | MIT | L0073 |
| core_detect | 1.0.0 | `MIT/Apache-2.0` | MIT | L0079 |
| coreaudio-rs | 0.11.3 | `MIT/Apache-2.0` | MIT | L0080 |
| coreaudio-sys | 0.2.18 | `MIT` | MIT | L0080 |
| cpal | 0.15.3 | `Apache-2.0` | Apache-2.0 | L0003 |
| cpubits | 0.1.1 | `MIT OR Apache-2.0` | MIT | L0081 |
| cpufeatures | 0.2.17 | `MIT OR Apache-2.0` | MIT | L0082 |
| cpufeatures | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0068 |
| crc | 3.4.0 | `MIT OR Apache-2.0` | MIT | L0083 |
| crc-catalog | 2.5.0 | `MIT OR Apache-2.0` | MIT | L0084 |
| crc32fast | 1.5.0 | `MIT OR Apache-2.0` | MIT | L0085 |
| crossbeam-channel | 0.5.16 | `MIT OR Apache-2.0` | MIT | L0086, L0014 |
| crossbeam-utils | 0.8.22 | `MIT OR Apache-2.0` | MIT | L0086 |
| crunchy | 0.2.4 | `MIT` | MIT | L0087 |
| crypto-common | 0.1.7 | `MIT OR Apache-2.0` | MIT | L0088 |
| crypto-common | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0089 |
| ctr | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0066 |
| ctutils | 0.4.9 | `Apache-2.0 OR MIT` | MIT | L0090 |
| cursor-icon | 1.2.0 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0091 |
| dasp_sample | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0092 |
| data-url | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0093 |
| dbl | 0.5.0 | `MIT OR Apache-2.0` | MIT | L0056 |
| deranged | 0.5.8 | `MIT OR Apache-2.0` | MIT | L0094 |
| derive_arbitrary | 1.4.2 | `MIT OR Apache-2.0` | MIT | L0045 |
| digest | 0.10.7 | `MIT OR Apache-2.0` | MIT | L0075 |
| digest | 0.11.3 | `MIT OR Apache-2.0` | MIT | L0095 |
| dispatch | 0.2.0 | `MIT` | MIT | L0096 |
| dispatch2 | 0.3.1 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0097 |
| displaydoc | 0.2.7 | `MIT OR Apache-2.0` | MIT | L0034 |
| dlib | 0.5.3 | `MIT` | MIT | L0098 |
| document-features | 0.2.12 | `MIT OR Apache-2.0` | MIT | L0099 |
| downcast-rs | 1.2.1 | `MIT/Apache-2.0` | MIT | L0100 |
| dpi | 0.1.2 | `Apache-2.0 AND MIT` | MIT, Apache-2.0 | L0004, L0101 |
| dunce | 1.0.5 | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0005 |
| ecolor | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0102 |
| eframe | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0103 |
| egui | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0103 |
| egui-wgpu | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0104 |
| egui-winit | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0103 |
| egui_glow | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0103 |
| either | 1.19.0 | `MIT OR Apache-2.0` | MIT | L0080 |
| emath | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0103 |
| encoding_rs | 0.8.44 | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | MIT, BSD-3-Clause | L0105, L0023 |
| endi | 1.1.1 | `MIT` | MIT | L0034 |
| enumflags2 | 0.7.12 | `MIT OR Apache-2.0` | MIT | L0106 |
| enumflags2_derive | 0.7.12 | `MIT OR Apache-2.0` | MIT | L0107 |
| epaint | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0103 |
| epaint_default_fonts | 0.38.0 | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | MIT, OFL-1.1, Ubuntu-font-1.0 | L0030, L0109, L0108, L0260, L0262 |
| equivalent | 1.0.2 | `Apache-2.0 OR MIT` | MIT | L0110 |
| errno | 0.3.14 | `MIT OR Apache-2.0` | MIT | L0111 |
| error-code | 3.4.0 | `BSL-1.0` | BSL-1.0 | L0027 |
| euclid | 0.22.14 | `MIT OR Apache-2.0` | MIT | L0073 |
| event-listener | 5.4.2 | `Apache-2.0 OR MIT` | MIT | L0034 |
| event-listener-strategy | 0.5.4 | `Apache-2.0 OR MIT` | MIT | L0034 |
| fallible-iterator | 0.3.0 | `MIT/Apache-2.0` | MIT | L0112 |
| fallible-streaming-iterator | 0.1.9 | `MIT/Apache-2.0` | MIT | L0113 |
| fastrand | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| fax | 0.2.7 | `MIT` | MIT | L0114 |
| fdeflate | 0.3.7 | `MIT OR Apache-2.0` | MIT | L0115 |
| fearless_simd | 1.3.0 | `Apache-2.0 OR MIT` | MIT | L0116 |
| fearless_simd_macros | 0.1.0 | `Apache-2.0 OR MIT` | MIT | L0117 |
| filetime | 0.2.29 | `MIT/Apache-2.0` | MIT | L0067 |
| filetime_creation | 0.2.0 | `MIT/Apache-2.0` | MIT | L0067 |
| find-msvc-tools | 0.1.11 | `MIT OR Apache-2.0` | MIT | L0067 |
| fixedbitset | 0.5.9 | `MIT OR Apache-2.0` | MIT | L0118 |
| flate2 | 1.1.9 | `MIT OR Apache-2.0` | MIT | L0119 |
| float-cmp | 0.9.0 | `MIT` | MIT | L0120 |
| foldhash | 0.1.5 | `Zlib` | Zlib | L0266 |
| foldhash | 0.2.0 | `Zlib` | Zlib | L0266 |
| font-types | 0.12.7 | `MIT OR Apache-2.0` | MIT | L0121 |
| foreign-types | 0.5.0 | `MIT/Apache-2.0` | MIT | L0122 |
| foreign-types-macros | 0.2.4 | `MIT/Apache-2.0` | MIT | L0122 |
| foreign-types-shared | 0.3.1 | `MIT/Apache-2.0` | MIT | L0122 |
| futures-core | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0123 |
| futures-io | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0123 |
| futures-lite | 2.6.1 | `Apache-2.0 OR MIT` | MIT | L0034, L0015 |
| futures-macro | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0123 |
| futures-task | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0123 |
| futures-util | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0123 |
| generic-array | 0.14.7 | `MIT` | MIT | L0124 |
| gethostname | 1.1.0 | `Apache-2.0` | Apache-2.0 | L0006 |
| getrandom | 0.3.4 | `MIT OR Apache-2.0` | MIT | L0125 |
| getrandom | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0126 |
| ghash | 0.6.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| gif | 0.14.2 | `MIT OR Apache-2.0` | MIT | L0127 |
| gl_generator | 0.14.0 | `Apache-2.0` | Apache-2.0 | L0007 |
| glifo | 0.5.0 | `Apache-2.0 OR MIT` | MIT | L0128 |
| glob | 0.3.4 | `MIT OR Apache-2.0` | MIT | L0054 |
| glow | 0.17.0 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0034 |
| glutin | 0.32.3 | `Apache-2.0` | Apache-2.0 | L0008 |
| glutin-winit | 0.5.0 | `MIT` | MIT | L0129 |
| glutin_egl_sys | 0.7.1 | `Apache-2.0` | Apache-2.0 | L0008 |
| glutin_glx_sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0008 |
| glutin_wgl_sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0008 |
| guillotiere | 0.7.0 | `MIT/Apache-2.0` | MIT | L0130 |
| half | 2.7.1 | `MIT OR Apache-2.0` | MIT | L0042 |
| harfrust | 0.15.0 | `MIT` | MIT | L0131 |
| hashbrown | 0.14.5 | `MIT OR Apache-2.0` | MIT | L0132 |
| hashbrown | 0.15.5 | `MIT OR Apache-2.0` | MIT | L0132 |
| hashbrown | 0.17.1 | `MIT OR Apache-2.0` | MIT | L0132 |
| hashlink | 0.9.1 | `MIT OR Apache-2.0` | MIT | L0133 |
| hermit-abi | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0034 |
| hex | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0134 |
| hkdf | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0135 |
| hmac | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0075 |
| hybrid-array | 0.4.16 | `MIT OR Apache-2.0` | MIT | L0076 |
| image | 0.25.10 | `MIT OR Apache-2.0` | MIT | L0115 |
| image-webp | 0.2.4 | `MIT OR Apache-2.0` | MIT | L0115 |
| imagesize | 0.15.0 | `MIT` | MIT | L0136 |
| indexmap | 2.14.0 | `Apache-2.0 OR MIT` | MIT | L0137 |
| inout | 0.2.6 | `MIT OR Apache-2.0` | MIT | L0138 |
| itertools | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0080 |
| itertools | 0.15.0 | `MIT OR Apache-2.0` | MIT | L0080 |
| itoa | 1.0.19 | `MIT OR Apache-2.0` | MIT | L0034 |
| jiff | 1.1.1 | `Unlicense OR MIT` | MIT | L0029, L0039 |
| jiff-core | 1.1.1 | `Unlicense OR MIT` | MIT | L0029, L0039 |
| jiff-static | 1.1.1 | `Unlicense OR MIT` | MIT | L0029, L0039 |
| jni | 0.21.1 | `MIT/Apache-2.0` | MIT | L0139 |
| jni | 0.22.4 | `MIT OR Apache-2.0` | MIT | L0140 |
| jni-macros | 0.22.4 | `MIT OR Apache-2.0` | MIT | L0141 |
| jni-sys | 0.3.1 | `MIT OR Apache-2.0` | MIT | L0142 |
| jni-sys | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0142 |
| jni-sys-macros | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0143 |
| jobserver | 0.1.35 | `MIT OR Apache-2.0` | MIT | L0067 |
| js-sys | 0.3.104 | `MIT OR Apache-2.0` | MIT | L0067 |
| kamadak-exif | 0.6.2 | `BSD-2-Clause` | BSD-2-Clause | L0020 |
| keyring | 4.2.0 | `MIT OR Apache-2.0` | MIT | L0044 |
| keyring-core | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0044 |
| khronos_api | 3.1.0 | `Apache-2.0` | Apache-2.0 | L0009 |
| kurbo | 0.13.1 | `Apache-2.0 OR MIT` | MIT | L0116 |
| libbz2-rs-sys | 0.2.8 | `bzip2-1.0.6` | bzip2-1.0.6 | L0025 |
| libc | 0.2.189 | `MIT OR Apache-2.0` | MIT | L0144 |
| libloading | 0.8.9 | `ISC` | ISC | L0028 |
| libm | 0.2.16 | `MIT` | MIT | L0017 |
| libredox | 0.1.20 | `MIT` | MIT | L0145 |
| libsqlite3-sys | 0.28.0 | `MIT` | MIT | L0146 |
| linebender_resource_handle | 0.1.1 | `Apache-2.0 OR MIT` | MIT | L0042 |
| linux-raw-sys | 0.12.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0034 |
| linux-raw-sys | 0.4.15 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0034 |
| litrs | 1.0.0 | `MIT OR Apache-2.0` | MIT | L0147 |
| lock_api | 0.4.14 | `MIT OR Apache-2.0` | MIT | L0148 |
| log | 0.4.35 | `MIT OR Apache-2.0` | MIT | L0054 |
| lz4rip | 0.12.20 | `MIT` | MIT | L0149 |
| lz4rip-core | 0.7.2 | `MIT` | MIT | L0149 |
| lz4rip-decode | 0.11.8 | `MIT` | MIT | L0149 |
| lz4rip-encode | 0.10.27 | `MIT` | MIT | L0149 |
| lzma-rust | 0.1.7 | `Apache-2.0` | Apache-2.0 | L0010 |
| lzma-rust2 | 0.26.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| mach2 | 0.4.3 | `BSD-2-Clause OR MIT OR Apache-2.0` | MIT | L0150 |
| md-5 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0151 |
| md4 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0152 |
| memchr | 2.8.3 | `Unlicense OR MIT` | MIT | L0029, L0039 |
| memmap2 | 0.9.11 | `MIT OR Apache-2.0` | MIT | L0153 |
| memoffset | 0.9.1 | `MIT` | MIT | L0154 |
| minimal-lexical | 0.2.1 | `MIT/Apache-2.0` | MIT | L0034 |
| miniz_oxide | 0.8.9 | `MIT OR Zlib OR Apache-2.0` | MIT | L0155, L0156 |
| mio | 1.2.4 | `MIT` | MIT | L0157 |
| moxcms | 0.8.1 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 | L0011 |
| multiversion_no_op | 1.0.0 | `Apache-2.0 OR MIT` | MIT | L0105 |
| mutate_once | 0.1.2 | `BSD-2-Clause` | BSD-2-Clause | L0021 |
| naga | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0158 |
| naga-types | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0158 |
| ndk | 0.8.0 | `MIT OR Apache-2.0` | MIT | L0159 |
| ndk | 0.9.0 | `MIT OR Apache-2.0` | MIT | L0159 |
| ndk-context | 0.1.1 | `MIT OR Apache-2.0` | MIT | L0160 |
| ndk-sys | 0.5.0+25.2.9519653 | `MIT OR Apache-2.0` | MIT | L0160 |
| ndk-sys | 0.6.0+11769913 | `MIT OR Apache-2.0` | MIT | L0160 |
| nohash-hasher | 0.2.0 | `Apache-2.0 OR MIT` | MIT | L0161 |
| nom | 7.1.3 | `MIT` | MIT | L0162 |
| nom | 8.0.0 | `MIT` | MIT | L0162 |
| normpath | 1.5.2 | `MIT OR Apache-2.0` | MIT | L0163, L0018 |
| nt-time | 0.8.1 | `Apache-2.0 OR MIT` | MIT | L0164 |
| num | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0054 |
| num-bigint | 0.4.8 | `MIT OR Apache-2.0` | MIT | L0054 |
| num-complex | 0.4.6 | `MIT OR Apache-2.0` | MIT | L0054 |
| num-conv | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0165 |
| num-derive | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0054 |
| num-integer | 0.1.47 | `MIT OR Apache-2.0` | MIT | L0054 |
| num-iter | 0.1.46 | `MIT OR Apache-2.0` | MIT | L0054 |
| num-rational | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0054 |
| num-traits | 0.2.19 | `MIT OR Apache-2.0` | MIT | L0054 |
| num_enum | 0.7.6 | `BSD-3-Clause OR MIT OR Apache-2.0` | MIT | L0034 |
| num_enum_derive | 0.7.6 | `BSD-3-Clause OR MIT OR Apache-2.0` | MIT | L0034 |
| objc-sys | 0.3.5 | `MIT` | MIT | L0058 |
| objc2 | 0.5.2 | `MIT` | MIT | L0057 |
| objc2 | 0.6.5 | `MIT` | MIT | L0058 |
| objc2-app-kit | 0.2.2 | `MIT` | MIT | L0166 |
| objc2-app-kit | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0166 |
| objc2-cloud-kit | 0.2.2 | `MIT` | MIT | L0167 |
| objc2-contacts | 0.2.2 | `MIT` | MIT | L0168 |
| objc2-core-data | 0.2.2 | `MIT` | MIT | L0169 |
| objc2-core-foundation | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0170 |
| objc2-core-graphics | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0171 |
| objc2-core-image | 0.2.2 | `MIT` | MIT | L0172 |
| objc2-core-location | 0.2.2 | `MIT` | MIT | L0173 |
| objc2-encode | 4.1.0 | `MIT` | MIT | L0058 |
| objc2-foundation | 0.2.2 | `MIT` | MIT | L0174 |
| objc2-foundation | 0.3.2 | `MIT` | MIT | L0174 |
| objc2-io-surface | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0175 |
| objc2-link-presentation | 0.2.2 | `MIT` | MIT | L0176 |
| objc2-metal | 0.2.2 | `MIT` | MIT | L0177 |
| objc2-quartz-core | 0.2.2 | `MIT` | MIT | L0178 |
| objc2-symbols | 0.2.2 | `MIT` | MIT | L0179 |
| objc2-ui-kit | 0.2.2 | `MIT` | MIT | L0180 |
| objc2-ui-kit | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0180 |
| objc2-uniform-type-identifiers | 0.2.2 | `MIT` | MIT | L0181 |
| objc2-user-notifications | 0.2.2 | `MIT` | MIT | L0182 |
| oboe | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0012 |
| oboe-sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0012 |
| once_cell | 1.21.4 | `MIT OR Apache-2.0` | MIT | L0034 |
| opener | 0.8.5 | `MIT OR Apache-2.0` | MIT | L0042, L0183 |
| orbclient | 0.3.55 | `MIT` | MIT | L0184 |
| ordered-stream | 0.2.0 | `MIT OR Apache-2.0` | MIT | L0034 |
| os_pipe | 1.2.4 | `MIT` | MIT | L0185 |
| owned_ttf_parser | 0.25.1 | `Apache-2.0` | Apache-2.0 | L0001 |
| parking | 2.2.1 | `Apache-2.0 OR MIT` | MIT | L0034, L0013 |
| parking_lot | 0.12.5 | `MIT OR Apache-2.0` | MIT | L0148 |
| parking_lot_core | 0.9.12 | `MIT OR Apache-2.0` | MIT | L0148 |
| pbkdf2 | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0186 |
| peniko | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0116 |
| percent-encoding | 2.3.2 | `MIT OR Apache-2.0` | MIT | L0093 |
| petgraph | 0.8.3 | `MIT OR Apache-2.0` | MIT | L0031, L0080 |
| phf | 0.14.0 | `MIT` | MIT | L0187 |
| phf_generator | 0.14.0 | `MIT` | MIT | L0187 |
| phf_macros | 0.14.0 | `MIT` | MIT | L0187 |
| phf_shared | 0.14.0 | `MIT` | MIT | L0187 |
| pico-args | 0.5.0 | `MIT` | MIT | L0188 |
| pin-project | 1.1.13 | `Apache-2.0 OR MIT` | MIT | L0034 |
| pin-project-internal | 1.1.13 | `Apache-2.0 OR MIT` | MIT | L0034 |
| pin-project-lite | 0.2.17 | `Apache-2.0 OR MIT` | MIT | L0034 |
| piper | 0.2.5 | `MIT OR Apache-2.0` | MIT | L0034 |
| pkg-config | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0067 |
| plain | 0.2.3 | `MIT/Apache-2.0` | MIT | L0189 |
| png | 0.18.1 | `MIT OR Apache-2.0` | MIT | L0190 |
| polling | 3.11.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| polycool | 0.4.0 | `MIT OR Apache-2.0` | MIT | L0116 |
| polyval | 0.7.3 | `Apache-2.0 OR MIT` | MIT | L0037 |
| portable-atomic | 1.15.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| portable-atomic-util | 0.2.8 | `Apache-2.0 OR MIT` | MIT | L0034 |
| powerfmt | 0.2.0 | `MIT OR Apache-2.0` | MIT | L0191 |
| proc-macro-crate | 3.5.0 | `MIT OR Apache-2.0` | MIT | L0034 |
| proc-macro2 | 1.0.107 | `MIT OR Apache-2.0` | MIT | L0034 |
| profiling | 1.0.18 | `MIT OR Apache-2.0` | MIT | L0192 |
| pxfm | 0.1.30 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 | L0011 |
| quick-error | 2.0.1 | `MIT/Apache-2.0` | MIT | L0193 |
| quick-xml | 0.41.0 | `MIT` | MIT | L0194 |
| quote | 1.0.47 | `MIT OR Apache-2.0` | MIT | L0034 |
| r-efi | 5.3.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | MIT | L0195 |
| r-efi | 6.0.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | MIT | L0195 |
| rand_core | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0196 |
| raw-window-handle | 0.6.2 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0197 |
| read-fonts | 0.46.0 | `MIT OR Apache-2.0` | MIT | L0121 |
| redox_syscall | 0.4.1 | `MIT` | MIT | L0198 |
| redox_syscall | 0.5.18 | `MIT` | MIT | L0198 |
| redox_syscall | 0.9.2 | `MIT` | MIT | L0198 |
| regex | 1.13.2 | `MIT OR Apache-2.0` | MIT | L0054 |
| regex-automata | 0.4.19 | `MIT OR Apache-2.0` | MIT | L0054 |
| regex-syntax | 0.8.12 | `MIT OR Apache-2.0` | MIT | L0054 |
| renderdoc-sys | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0199 |
| resvg | 0.50.0 | `Apache-2.0 OR MIT` | MIT | L0200 |
| rgb | 0.8.53 | `MIT` | MIT | L0201 |
| roxmltree | 0.21.3 | `MIT OR Apache-2.0` | MIT | L0202 |
| rusqlite | 0.31.0 | `MIT` | MIT | L0146 |
| rustc-hash | 1.1.0 | `Apache-2.0/MIT` | MIT | L0034 |
| rustc-hash | 2.1.3 | `Apache-2.0 OR MIT` | MIT | L0034 |
| rustc_version | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0148 |
| rustix | 0.38.44 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0034 |
| rustix | 1.1.4 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0034 |
| rustversion | 1.0.23 | `MIT OR Apache-2.0` | MIT | L0034 |
| same-file | 1.0.6 | `Unlicense/MIT` | MIT | L0029, L0203 |
| scoped-tls | 1.0.1 | `MIT/Apache-2.0` | MIT | L0067 |
| scopeguard | 1.2.0 | `MIT OR Apache-2.0` | MIT | L0204 |
| secret-service | 5.2.0 | `MIT OR Apache-2.0` | MIT | L0205 |
| security-framework | 3.7.0 | `MIT OR Apache-2.0` | MIT | L0206 |
| security-framework-sys | 2.17.0 | `MIT OR Apache-2.0` | MIT | L0206 |
| self_cell | 1.3.0 | `Apache-2.0 OR GPL-2.0-only` | Apache-2.0 | L0003 |
| semver | 1.0.28 | `MIT OR Apache-2.0` | MIT | L0034 |
| send_wrapper | 0.6.0 | `MIT/Apache-2.0` | MIT | L0034 |
| serde | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0034 |
| serde_core | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0034 |
| serde_derive | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0034 |
| serde_json | 1.0.157 | `MIT OR Apache-2.0` | MIT | L0034 |
| serde_repr | 0.1.21 | `MIT OR Apache-2.0` | MIT | L0034 |
| serde_spanned | 1.1.3 | `MIT OR Apache-2.0` | MIT | L0207 |
| sevenz-rust | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| sha1 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0151 |
| sha2 | 0.10.9 | `MIT OR Apache-2.0` | MIT | L0208 |
| sha2 | 0.11.3 | `MIT OR Apache-2.0` | MIT | L0151 |
| shlex | 1.3.0 | `MIT OR Apache-2.0` | MIT | L0209 |
| shlex | 2.0.1 | `MIT OR Apache-2.0` | MIT | L0209 |
| signal-hook-registry | 1.4.8 | `MIT OR Apache-2.0` | MIT | L0210 |
| simd-adler32 | 0.3.10 | `MIT` | MIT | L0211 |
| simd_cesu8 | 1.2.0 | `Apache-2.0 OR MIT` | MIT | L0034 |
| simdutf8 | 0.1.5 | `MIT OR Apache-2.0` | MIT | L0042 |
| simplecss | 0.2.2 | `Apache-2.0 OR MIT` | MIT | L0212 |
| siphasher | 1.0.3 | `MIT/Apache-2.0` | MIT | L0213 |
| skrifa | 0.49.0 | `MIT OR Apache-2.0` | MIT | L0121 |
| slab | 0.4.12 | `MIT` | MIT | L0214 |
| slotmap | 1.1.1 | `Zlib` | Zlib | L0267 |
| smallvec | 1.16.6 | `MIT OR Apache-2.0` | MIT | L0215 |
| smb2 | 0.44.0 | `MIT OR Apache-2.0` | MIT | L0216 |
| smithay-client-toolkit | 0.19.2 | `MIT` | MIT | L0064 |
| smithay-client-toolkit | 0.20.0 | `MIT` | MIT | L0064 |
| smithay-clipboard | 0.7.3 | `MIT` | MIT | L0217 |
| smol_str | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0034 |
| socket2 | 0.6.5 | `MIT OR Apache-2.0` | MIT | L0067 |
| stable_deref_trait | 1.2.1 | `MIT OR Apache-2.0` | MIT | L0218 |
| static_assertions | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0219 |
| strict-num | 0.1.1 | `MIT` | MIT | L0220 |
| svgtypes | 0.16.2 | `Apache-2.0 OR MIT` | MIT | L0221 |
| syn | 2.0.119 | `MIT OR Apache-2.0` | MIT | L0034 |
| syn | 3.0.10 | `MIT OR Apache-2.0` | MIT | L0034 |
| synstructure | 0.13.2 | `MIT` | MIT | L0222 |
| tar | 0.4.47 | `MIT OR Apache-2.0` | MIT | L0223 |
| tempfile | 3.27.0 | `MIT OR Apache-2.0` | MIT | L0224 |
| thiserror | 1.0.69 | `MIT OR Apache-2.0` | MIT | L0034 |
| thiserror | 2.0.20 | `MIT OR Apache-2.0` | MIT | L0034 |
| thiserror-impl | 1.0.69 | `MIT OR Apache-2.0` | MIT | L0034 |
| thiserror-impl | 2.0.20 | `MIT OR Apache-2.0` | MIT | L0034 |
| tiff | 0.11.3 | `MIT` | MIT | L0225 |
| time | 0.3.55 | `MIT OR Apache-2.0` | MIT | L0226 |
| time-core | 0.1.9 | `MIT OR Apache-2.0` | MIT | L0226 |
| time-macros | 0.2.32 | `MIT OR Apache-2.0` | MIT | L0226 |
| tiny-skia | 0.12.0 | `BSD-3-Clause` | BSD-3-Clause | L0024 |
| tiny-skia-path | 0.12.0 | `BSD-3-Clause` | BSD-3-Clause | L0024 |
| tokio | 1.54.2 | `MIT` | MIT | L0227 |
| toml | 1.2.3+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0207 |
| toml_datetime | 1.1.3+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0207 |
| toml_edit | 0.25.13+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0207 |
| toml_parser | 1.1.7+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0207 |
| toml_writer | 1.2.0+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0207 |
| tracing | 0.1.44 | `MIT` | MIT | L0228 |
| tracing-attributes | 0.1.31 | `MIT` | MIT | L0228 |
| tracing-core | 0.1.36 | `MIT` | MIT | L0228 |
| trash | 5.4.2 | `MIT` | MIT | L0229 |
| tree_magic_mini | 3.2.2 | `MIT` | MIT | L0230 |
| ttf-parser | 0.25.1 | `MIT OR Apache-2.0` | MIT | L0221 |
| type-map | 0.5.1 | `MIT/Apache-2.0` | MIT | L0231 |
| typenum | 1.20.1 | `MIT OR Apache-2.0` | MIT | L0032, L0232 |
| uds_windows | 1.2.1 | `MIT` | MIT | L0233 |
| unicode-general-category | 1.1.0 | `Apache-2.0` | Apache-2.0 | L0004 |
| unicode-ident | 1.0.24 | `(MIT OR Apache-2.0) AND Unicode-3.0` | MIT, Unicode-3.0 | L0034, L0263 |
| unicode-properties | 0.1.5 | `(MIT OR Apache-2.0) AND Unicode-3.0` | MIT, Unicode-3.0 | L0234, L0264 |
| unicode-segmentation | 1.13.3 | `MIT OR Apache-2.0` | MIT | L0234 |
| unicode-width | 0.1.14 | `MIT OR Apache-2.0` | MIT | L0234 |
| universal-hash | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0235 |
| urlencoding | 2.1.3 | `MIT` | MIT | L0236 |
| usvg | 0.50.0 | `Apache-2.0 OR MIT` | MIT | L0200 |
| uuid | 1.29.3 | `Apache-2.0 OR MIT` | MIT | L0237 |
| vcpkg | 0.2.15 | `MIT/Apache-2.0` | MIT | L0238 |
| vello_common | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0239 |
| vello_cpu | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0239 |
| version_check | 0.9.5 | `MIT/Apache-2.0` | MIT | L0240 |
| walkdir | 2.5.0 | `Unlicense/MIT` | MIT | L0029, L0039 |
| wasi | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0034 |
| wasip2 | 1.0.4+wasi-0.2.12 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0034 |
| wasm-bindgen | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0067 |
| wasm-bindgen-futures | 0.4.77 | `MIT OR Apache-2.0` | MIT | L0067 |
| wasm-bindgen-macro | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0067 |
| wasm-bindgen-macro-support | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0067 |
| wasm-bindgen-shared | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0067 |
| wayland-backend | 0.3.17 | `MIT` | MIT | L0241 |
| wayland-client | 0.31.15 | `MIT` | MIT | L0241 |
| wayland-csd-frame | 0.3.0 | `MIT` | MIT | L0091 |
| wayland-cursor | 0.31.14 | `MIT` | MIT | L0241 |
| wayland-protocols | 0.32.13 | `MIT` | MIT | L0241, L0242 |
| wayland-protocols-experimental | 20250721.0.1 | `MIT` | MIT | L0241 |
| wayland-protocols-misc | 0.3.12 | `MIT` | MIT | L0241 |
| wayland-protocols-plasma | 0.3.12 | `MIT` | MIT | L0241 |
| wayland-protocols-wlr | 0.3.12 | `MIT` | MIT | L0241 |
| wayland-scanner | 0.31.11 | `MIT` | MIT | L0241 |
| wayland-sys | 0.31.11 | `MIT` | MIT | L0241 |
| web-sys | 0.3.104 | `MIT OR Apache-2.0` | MIT | L0067 |
| web-time | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0243 |
| weezl | 0.1.12 | `MIT OR Apache-2.0` | MIT | L0244 |
| wgpu | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0158 |
| wgpu-core | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0158 |
| wgpu-core-deps-windows-linux-android | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0158 |
| wgpu-hal | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0158 |
| wgpu-naga-bridge | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0158 |
| wgpu-types | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0158 |
| winapi-util | 0.1.11 | `Unlicense OR MIT` | MIT | L0029, L0203 |
| windows | 0.54.0 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows | 0.62.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-collections | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-core | 0.54.0 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-core | 0.62.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-future | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-implement | 0.60.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-interface | 0.59.3 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-link | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-native-keyring-store | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0044 |
| windows-numerics | 0.3.1 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-result | 0.1.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-result | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-strings | 0.5.1 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-sys | 0.45.0 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-sys | 0.52.0 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-sys | 0.59.0 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-sys | 0.61.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-targets | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-targets | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows-threading | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_aarch64_gnullvm | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_aarch64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_aarch64_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_aarch64_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_i686_gnu | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_i686_gnu | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_i686_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_i686_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_i686_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_x86_64_gnu | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_x86_64_gnu | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_x86_64_gnullvm | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_x86_64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_x86_64_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0245 |
| windows_x86_64_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0245 |
| winit | 0.30.13 | `Apache-2.0` | Apache-2.0 | L0004 |
| winnow | 1.0.4 | `MIT` | MIT | L0246 |
| winresource | 0.1.34 | `MIT` | MIT | L0247 |
| wit-bindgen | 0.57.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0034 |
| wl-clipboard-rs | 0.9.5 | `MIT OR Apache-2.0` | MIT | L0248 |
| x11-dl | 2.21.0 | `MIT` | MIT | L0034 |
| x11rb | 0.13.2 | `MIT OR Apache-2.0` | MIT | L0249 |
| x11rb-protocol | 0.13.2 | `MIT OR Apache-2.0` | MIT | L0249 |
| xcursor | 0.3.11 | `MIT` | MIT | L0250 |
| xkbcommon-dl | 0.4.2 | `MIT` | MIT | L0251 |
| xkeysym | 0.2.1 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0252 |
| xml-rs | 0.8.29 | `MIT` | MIT | L0253 |
| yoke | 0.8.3 | `Unicode-3.0` | Unicode-3.0 | L0265 |
| yoke-derive | 0.8.2 | `Unicode-3.0` | Unicode-3.0 | L0265 |
| zbus | 5.19.0 | `MIT` | MIT | L0254 |
| zbus-lockstep | 0.5.2 | `MIT` | MIT | L0034 |
| zbus-lockstep-macros | 0.5.2 | `MIT` | MIT | L0034 |
| zbus-secret-service-keyring-store | 1.0.1 | `MIT OR Apache-2.0` | MIT | L0044 |
| zbus_macros | 5.19.0 | `MIT` | MIT | L0254 |
| zbus_names | 4.3.5 | `MIT` | MIT | L0254 |
| zbus_xml | 5.2.1 | `MIT` | MIT | L0254 |
| zcheapstr | 1.4.0 | `MIT` | MIT | L0255 |
| zerocopy | 0.8.56 | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT | L0256 |
| zerocopy-derive | 0.8.56 | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT | L0256 |
| zerofrom | 0.1.8 | `Unicode-3.0` | Unicode-3.0 | L0265 |
| zerofrom-derive | 0.1.7 | `Unicode-3.0` | Unicode-3.0 | L0265 |
| zeroize | 1.9.0 | `Apache-2.0 OR MIT` | MIT | L0257 |
| zip | 2.4.2 | `MIT` | MIT | L0258 |
| zmij | 1.0.23 | `MIT` | MIT | L0034 |
| zune-core | 0.5.3 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0259 |
| zune-jpeg | 0.5.15 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0259 |
| zvariant | 5.15.1 | `MIT` | MIT | L0254 |
| zvariant_derive | 5.15.1 | `MIT` | MIT | L0254 |
| zvariant_utils | 4.2.0 | `MIT` | MIT | L0034 |

## Notice files and attributions

The following packages ship additional notice/attribution files (full text in `THIRD_PARTY_LICENSES.txt`):

- **atomic-waker 1.1.2** — L0015
- **cfg_aliases 0.2.2** — L0071
- **crossbeam-channel 0.5.16** — L0014
- **futures-lite 2.6.1** — L0015
- **normpath 1.5.2** — L0018
- **opener 0.8.5** — L0183
- **parking 2.2.1** — L0013

## Text index

| ID | License / notice kind | Used by | Source file |
|---|---|---|---|
| L0001 | Apache-2.0 | ab_glyph 0.2.32, ab_glyph_rasterizer 0.1.10, owned_ttf_parser 0.25.1 | LICENSE |
| L0002 | Apache-2.0 | accesskit_winit 0.34.3 | generated fallback (Apache-2.0) |
| L0003 | Apache-2.0 | clang-sys 1.9.1, codespan-reporting 0.13.1, cpal 0.15.3, lzma-rust2 0.26.1, self_cell 1.3.0, sevenz-rust 0.6.1 | LICENSE, LICENSE-APACHE, LICENSE.txt |
| L0004 | Apache-2.0 | dpi 0.1.2, unicode-general-category 1.1.0, winit 0.30.13 | LICENSE |
| L0005 | Apache-2.0 | dunce 1.0.5 | generated fallback (Apache-2.0) |
| L0006 | Apache-2.0 | gethostname 1.1.0 | LICENSE |
| L0007 | Apache-2.0 | gl_generator 0.14.0 | generated fallback (Apache-2.0) |
| L0008 | Apache-2.0 | glutin 0.32.3, glutin_egl_sys 0.7.1, glutin_glx_sys 0.6.1, glutin_wgl_sys 0.6.1 | LICENSE |
| L0009 | Apache-2.0 | khronos_api 3.1.0 | generated fallback (Apache-2.0) |
| L0010 | Apache-2.0 | lzma-rust 0.1.7 | generated fallback (Apache-2.0) |
| L0011 | Apache-2.0 | moxcms 0.8.1, pxfm 0.1.30 | LICENSE-APACHE.md |
| L0012 | Apache-2.0 | oboe 0.6.1, oboe-sys 0.6.1 | generated fallback (Apache-2.0) |
| L0013 | Apache-2.0 | parking 2.2.1 | LICENSE-THIRD-PARTY |
| L0014 | Apache-2.0, BSD-3-Clause, MIT | crossbeam-channel 0.5.16 | LICENSE-THIRD-PARTY |
| L0015 | Apache-2.0, MIT | atomic-waker 1.1.2, futures-lite 2.6.1 | LICENSE-THIRD-PARTY |
| L0016 | Apache-2.0, MIT | chrono 0.4.45 | LICENSE.txt |
| L0017 | Apache-2.0, MIT | libm 0.2.16 | LICENSE.txt |
| L0018 | Apache-2.0, MIT | normpath 1.5.2 | LICENSE-THIRD-PARTY |
| L0019 | BSD-2-Clause | arrayref 0.3.9 | LICENSE |
| L0020 | BSD-2-Clause | kamadak-exif 0.6.2 | LICENSE |
| L0021 | BSD-2-Clause | mutate_once 0.1.2 | LICENSE |
| L0022 | BSD-3-Clause | bindgen 0.72.1 | LICENSE |
| L0023 | BSD-3-Clause | encoding_rs 0.8.44 | LICENSE-WHATWG |
| L0024 | BSD-3-Clause | tiny-skia 0.12.0, tiny-skia-path 0.12.0 | LICENSE |
| L0025 | BSD-3-Clause, Zlib, bzip2-1.0.6 | libbz2-rs-sys 0.2.8 | LICENSE |
| L0026 | BSL-1.0 | clipboard-win 5.4.1 | generated fallback (BSL-1.0) |
| L0027 | BSL-1.0 | error-code 3.4.0 | LICENSE |
| L0028 | ISC | libloading 0.8.9 | LICENSE |
| L0029 | License | aho-corasick 1.1.5, byteorder 1.5.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.3, same-file 1.0.6, walkdir 2.5.0, winapi-util 0.1.11 | COPYING |
| L0030 | License | epaint_default_fonts 0.38.0 | egui-icons.txt |
| L0031 | License | petgraph 0.8.3 | LICENSE.md |
| L0032 | License | typenum 1.20.1 | LICENSE |
| L0033 | MIT | accesskit 0.25.2, accesskit_atspi_common 0.21.2, accesskit_consumer 0.39.3, accesskit_ios 0.3.0, accesskit_macos 0.27.3, accesskit_unix 0.24.2, accesskit_win… | generated fallback (MIT) |
| L0034 | MIT | adler2 2.0.1, async-channel 2.5.0, async-executor 1.14.0, async-io 2.6.0, async-lock 3.4.2, async-process 2.5.0, async-recursion 1.1.1, async-signal 0.2.14, … | LICENSE, LICENSE-MIT, LICENSE-MIT.txt |
| L0035 | MIT | aead 0.6.1 | LICENSE-MIT |
| L0036 | MIT | aes 0.9.4 | LICENSE-MIT |
| L0037 | MIT | aes-gcm 0.11.1, ghash 0.6.0, polyval 0.7.3 | LICENSE-MIT |
| L0038 | MIT | ahash 0.8.12 | LICENSE-MIT |
| L0039 | MIT | aho-corasick 1.1.5, byteorder 1.5.0, byteorder-lite 0.1.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.3, walkdir 2.5.0 | LICENSE-MIT |
| L0040 | MIT | alsa 0.9.1 | LICENSE-MIT |
| L0041 | MIT | alsa-sys 0.3.1 | LICENSE |
| L0042 | MIT | android-activity 0.6.1, color 0.3.3, half 2.7.1, linebender_resource_handle 0.1.1, opener 0.8.5, simdutf8 0.1.5 | LICENSE-MIT |
| L0043 | MIT | android-properties 0.2.2 | LICENSE |
| L0044 | MIT | apple-native-keyring-store 1.0.3, keyring 4.2.0, keyring-core 1.1.0, windows-native-keyring-store 1.1.0, zbus-secret-service-keyring-store 1.0.1 | LICENSE-MIT |
| L0045 | MIT | arbitrary 1.4.2, derive_arbitrary 1.4.2 | LICENSE-MIT |
| L0046 | MIT | arboard 3.7.0 | LICENSE-MIT.txt |
| L0047 | MIT | arrayvec 0.7.8 | LICENSE-MIT |
| L0048 | MIT | as-raw-xcb-connection 1.0.1 | LICENSE-MIT |
| L0049 | MIT | async-broadcast 0.7.2 | LICENSE-MIT |
| L0050 | MIT | atspi 0.29.0, atspi-common 0.13.0, atspi-proxies 0.13.0 | LICENSE-MIT.txt |
| L0051 | MIT | autocfg 1.5.1 | LICENSE-MIT |
| L0052 | MIT | bit-set 0.10.0 | LICENSE-MIT |
| L0053 | MIT | bit-set 0.6.0, bit-vec 0.7.0, bit-vec 0.9.1 | LICENSE-MIT |
| L0054 | MIT | bitflags 1.3.2, bitflags 2.13.1, glob 0.3.4, log 0.4.35, num 0.4.3, num-bigint 0.4.8, num-complex 0.4.6, num-derive 0.4.2, num-integer 0.1.47, num-iter 0.1.4… | LICENSE-MIT |
| L0055 | MIT | block-buffer 0.10.4 | LICENSE-MIT |
| L0056 | MIT | block-buffer 0.12.2, block-padding 0.4.2, dbl 0.5.0 | LICENSE-MIT |
| L0057 | MIT | block2 0.5.1, objc2 0.5.2 | generated fallback (MIT) |
| L0058 | MIT | block2 0.6.2, objc-sys 0.3.5, objc2 0.6.5, objc2-encode 4.1.0 | generated fallback (MIT) |
| L0059 | MIT | bstr 1.14.0 | LICENSE-MIT |
| L0060 | MIT | bumpalo 3.20.3 | LICENSE-MIT |
| L0061 | MIT | bytemuck 1.25.2, bytemuck_derive 1.12.0 | LICENSE-MIT |
| L0062 | MIT | bytes 1.12.1 | LICENSE |
| L0063 | MIT | bzip2 0.6.1 | LICENSE-MIT |
| L0064 | MIT | calloop 0.13.0, calloop 0.14.4, smithay-client-toolkit 0.19.2, smithay-client-toolkit 0.20.0 | LICENSE.txt |
| L0065 | MIT | calloop-wayland-source 0.3.0, calloop-wayland-source 0.4.1 | LICENSE.txt |
| L0066 | MIT | cbc 0.2.1, ctr 0.10.1 | LICENSE-MIT |
| L0067 | MIT | cc 1.4.3, cfg-if 1.0.4, filetime 0.2.29, filetime_creation 0.2.0, find-msvc-tools 0.1.11, jobserver 0.1.35, js-sys 0.3.104, pkg-config 0.3.34, scoped-tls 1.0… | LICENSE-MIT |
| L0068 | MIT | ccm 0.6.1, const-oid 0.10.3, cpufeatures 0.3.2 | LICENSE-MIT |
| L0069 | MIT | cesu8 1.1.0 | generated fallback (MIT) |
| L0070 | MIT | cexpr 0.6.0 | LICENSE-MIT |
| L0071 | MIT | cfg_aliases 0.2.2 | NOTICES.md |
| L0072 | MIT | cfg_aliases 0.2.2 | LICENSE |
| L0073 | MIT | cgl 0.3.2, core-foundation 0.10.1, core-foundation 0.9.4, core-foundation-sys 0.8.7, core-graphics 0.23.2, core-graphics-types 0.1.3, euclid 0.22.14 | LICENSE-MIT |
| L0074 | MIT | cipher 0.5.2 | LICENSE-MIT |
| L0075 | MIT | cmac 0.8.0, digest 0.10.7, hmac 0.13.0 | LICENSE-MIT |
| L0076 | MIT | cmov 0.5.4, hybrid-array 0.4.16 | LICENSE-MIT |
| L0077 | MIT | color_quant 1.1.0 | LICENSE |
| L0078 | MIT | combine 4.6.7 | LICENSE |
| L0079 | MIT | core_detect 1.0.0 | LICENSE-MIT |
| L0080 | MIT | coreaudio-rs 0.11.3, coreaudio-sys 0.2.18, either 1.19.0, itertools 0.13.0, itertools 0.15.0, petgraph 0.8.3 | LICENSE, LICENSE-MIT |
| L0081 | MIT | cpubits 0.1.1 | LICENSE-MIT |
| L0082 | MIT | cpufeatures 0.2.17 | LICENSE-MIT |
| L0083 | MIT | crc 3.4.0 | LICENSE-MIT |
| L0084 | MIT | crc-catalog 2.5.0 | generated fallback (MIT) |
| L0085 | MIT | crc32fast 1.5.0 | LICENSE-MIT |
| L0086 | MIT | crossbeam-channel 0.5.16, crossbeam-utils 0.8.22 | LICENSE-MIT |
| L0087 | MIT | crunchy 0.2.4 | LICENSE |
| L0088 | MIT | crypto-common 0.1.7 | LICENSE-MIT |
| L0089 | MIT | crypto-common 0.2.2 | LICENSE-MIT |
| L0090 | MIT | ctutils 0.4.9 | LICENSE-MIT |
| L0091 | MIT | cursor-icon 1.2.0, wayland-csd-frame 0.3.0 | LICENSE, LICENSE-MIT |
| L0092 | MIT | dasp_sample 0.11.0 | generated fallback (MIT) |
| L0093 | MIT | data-url 0.3.2, percent-encoding 2.3.2 | LICENSE-MIT |
| L0094 | MIT | deranged 0.5.8 | LICENSE-MIT |
| L0095 | MIT | digest 0.11.3 | LICENSE-MIT |
| L0096 | MIT | dispatch 0.2.0 | generated fallback (MIT) |
| L0097 | MIT | dispatch2 0.3.1 | generated fallback (MIT) |
| L0098 | MIT | dlib 0.5.3 | LICENSE.txt |
| L0099 | MIT | document-features 0.2.12 | LICENSE-MIT |
| L0100 | MIT | downcast-rs 1.2.1 | LICENSE-MIT |
| L0101 | MIT | dpi 0.1.2 | LICENSE-LIBM-MIT |
| L0102 | MIT | ecolor 0.38.0 | generated fallback (MIT) |
| L0103 | MIT | eframe 0.38.0, egui 0.38.0, egui-winit 0.38.0, egui_glow 0.38.0, emath 0.38.0, epaint 0.38.0 | generated fallback (MIT) |
| L0104 | MIT | egui-wgpu 0.38.0 | generated fallback (MIT) |
| L0105 | MIT | encoding_rs 0.8.44, multiversion_no_op 1.0.0 | LICENSE-MIT |
| L0106 | MIT | enumflags2 0.7.12 | LICENSE-MIT |
| L0107 | MIT | enumflags2_derive 0.7.12 | LICENSE-MIT |
| L0108 | MIT | epaint_default_fonts 0.38.0 | Hack-Regular.txt |
| L0109 | MIT | epaint_default_fonts 0.38.0 | emoji-icon-font-mit-license.txt |
| L0110 | MIT | equivalent 1.0.2 | LICENSE-MIT |
| L0111 | MIT | errno 0.3.14 | LICENSE-MIT |
| L0112 | MIT | fallible-iterator 0.3.0 | LICENSE-MIT |
| L0113 | MIT | fallible-streaming-iterator 0.1.9 | LICENSE-MIT |
| L0114 | MIT | fax 0.2.7 | LICENSE |
| L0115 | MIT | fdeflate 0.3.7, image 0.25.10, image-webp 0.2.4 | LICENSE-MIT |
| L0116 | MIT | fearless_simd 1.3.0, kurbo 0.13.1, peniko 0.6.1, polycool 0.4.0 | LICENSE-MIT |
| L0117 | MIT | fearless_simd_macros 0.1.0 | LICENSE-MIT |
| L0118 | MIT | fixedbitset 0.5.9 | LICENSE-MIT |
| L0119 | MIT | flate2 1.1.9 | LICENSE-MIT |
| L0120 | MIT | float-cmp 0.9.0 | LICENSE |
| L0121 | MIT | font-types 0.12.7, read-fonts 0.46.0, skrifa 0.49.0 | LICENSE-MIT |
| L0122 | MIT | foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1 | LICENSE-MIT |
| L0123 | MIT | futures-core 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-task 0.3.34, futures-util 0.3.34 | LICENSE-MIT |
| L0124 | MIT | generic-array 0.14.7 | LICENSE |
| L0125 | MIT | getrandom 0.3.4 | LICENSE-MIT |
| L0126 | MIT | getrandom 0.4.3 | LICENSE-MIT |
| L0127 | MIT | gif 0.14.2 | LICENSE-MIT |
| L0128 | MIT | glifo 0.5.0 | LICENSE-MIT |
| L0129 | MIT | glutin-winit 0.5.0 | LICENSE |
| L0130 | MIT | guillotiere 0.7.0 | LICENSE-MIT |
| L0131 | MIT | harfrust 0.15.0 | LICENSE |
| L0132 | MIT | hashbrown 0.14.5, hashbrown 0.15.5, hashbrown 0.17.1 | LICENSE-MIT |
| L0133 | MIT | hashlink 0.9.1 | LICENSE-MIT |
| L0134 | MIT | hex 0.4.3 | LICENSE-MIT |
| L0135 | MIT | hkdf 0.13.0 | LICENSE-MIT |
| L0136 | MIT | imagesize 0.15.0 | LICENSE |
| L0137 | MIT | indexmap 2.14.0 | LICENSE-MIT |
| L0138 | MIT | inout 0.2.6 | LICENSE-MIT |
| L0139 | MIT | jni 0.21.1 | LICENSE-MIT |
| L0140 | MIT | jni 0.22.4 | generated fallback (MIT) |
| L0141 | MIT | jni-macros 0.22.4 | generated fallback (MIT) |
| L0142 | MIT | jni-sys 0.3.1, jni-sys 0.4.1 | LICENSE-MIT |
| L0143 | MIT | jni-sys-macros 0.4.1 | generated fallback (MIT) |
| L0144 | MIT | libc 0.2.189 | LICENSE-MIT |
| L0145 | MIT | libredox 0.1.20 | LICENSE |
| L0146 | MIT | libsqlite3-sys 0.28.0, rusqlite 0.31.0 | LICENSE |
| L0147 | MIT | litrs 1.0.0 | LICENSE-MIT |
| L0148 | MIT | lock_api 0.4.14, parking_lot 0.12.5, parking_lot_core 0.9.12, rustc_version 0.4.1 | LICENSE-MIT |
| L0149 | MIT | lz4rip 0.12.20, lz4rip-core 0.7.2, lz4rip-decode 0.11.8, lz4rip-encode 0.10.27 | LICENSE |
| L0150 | MIT | mach2 0.4.3 | LICENSE-MIT |
| L0151 | MIT | md-5 0.11.0, sha1 0.11.0, sha2 0.11.3 | LICENSE-MIT |
| L0152 | MIT | md4 0.11.0 | LICENSE-MIT |
| L0153 | MIT | memmap2 0.9.11 | LICENSE-MIT |
| L0154 | MIT | memoffset 0.9.1 | LICENSE |
| L0155 | MIT | miniz_oxide 0.8.9 | LICENSE |
| L0156 | MIT | miniz_oxide 0.8.9 | LICENSE-MIT.md |
| L0157 | MIT | mio 1.2.4 | LICENSE |
| L0158 | MIT | naga 30.0.2, naga-types 30.0.2, wgpu 30.0.2, wgpu-core 30.0.2, wgpu-core-deps-windows-linux-android 30.0.2, wgpu-hal 30.0.2, wgpu-naga-bridge 30.0.2, wgpu-ty… | LICENSE.MIT |
| L0159 | MIT | ndk 0.8.0, ndk 0.9.0 | generated fallback (MIT) |
| L0160 | MIT | ndk-context 0.1.1, ndk-sys 0.5.0+25.2.9519653, ndk-sys 0.6.0+11769913 | generated fallback (MIT) |
| L0161 | MIT | nohash-hasher 0.2.0 | LICENSE-MIT |
| L0162 | MIT | nom 7.1.3, nom 8.0.0 | LICENSE |
| L0163 | MIT | normpath 1.5.2 | LICENSE-MIT |
| L0164 | MIT | nt-time 0.8.1 | generated fallback (MIT) |
| L0165 | MIT | num-conv 0.2.2 | LICENSE-MIT |
| L0166 | MIT | objc2-app-kit 0.2.2, objc2-app-kit 0.3.2 | generated fallback (MIT) |
| L0167 | MIT | objc2-cloud-kit 0.2.2 | generated fallback (MIT) |
| L0168 | MIT | objc2-contacts 0.2.2 | generated fallback (MIT) |
| L0169 | MIT | objc2-core-data 0.2.2 | generated fallback (MIT) |
| L0170 | MIT | objc2-core-foundation 0.3.2 | generated fallback (MIT) |
| L0171 | MIT | objc2-core-graphics 0.3.2 | generated fallback (MIT) |
| L0172 | MIT | objc2-core-image 0.2.2 | generated fallback (MIT) |
| L0173 | MIT | objc2-core-location 0.2.2 | generated fallback (MIT) |
| L0174 | MIT | objc2-foundation 0.2.2, objc2-foundation 0.3.2 | generated fallback (MIT) |
| L0175 | MIT | objc2-io-surface 0.3.2 | generated fallback (MIT) |
| L0176 | MIT | objc2-link-presentation 0.2.2 | generated fallback (MIT) |
| L0177 | MIT | objc2-metal 0.2.2 | generated fallback (MIT) |
| L0178 | MIT | objc2-quartz-core 0.2.2 | generated fallback (MIT) |
| L0179 | MIT | objc2-symbols 0.2.2 | generated fallback (MIT) |
| L0180 | MIT | objc2-ui-kit 0.2.2, objc2-ui-kit 0.3.2 | generated fallback (MIT) |
| L0181 | MIT | objc2-uniform-type-identifiers 0.2.2 | generated fallback (MIT) |
| L0182 | MIT | objc2-user-notifications 0.2.2 | generated fallback (MIT) |
| L0183 | MIT | opener 0.8.5 | LICENSE-THIRD-PARTY |
| L0184 | MIT | orbclient 0.3.55 | LICENSE |
| L0185 | MIT | os_pipe 1.2.4 | LICENSE |
| L0186 | MIT | pbkdf2 0.13.0 | LICENSE-MIT |
| L0187 | MIT | phf 0.14.0, phf_generator 0.14.0, phf_macros 0.14.0, phf_shared 0.14.0 | LICENSE |
| L0188 | MIT | pico-args 0.5.0 | LICENSE |
| L0189 | MIT | plain 0.2.3 | LICENSE-MIT |
| L0190 | MIT | png 0.18.1 | LICENSE-MIT |
| L0191 | MIT | powerfmt 0.2.0 | LICENSE-MIT |
| L0192 | MIT | profiling 1.0.18 | generated fallback (MIT) |
| L0193 | MIT | quick-error 2.0.1 | LICENSE-MIT |
| L0194 | MIT | quick-xml 0.41.0 | LICENSE-MIT.md |
| L0195 | MIT | r-efi 5.3.0, r-efi 6.0.0 | generated fallback (MIT) |
| L0196 | MIT | rand_core 0.10.1 | LICENSE-MIT |
| L0197 | MIT | raw-window-handle 0.6.2 | LICENSE-MIT.md |
| L0198 | MIT | redox_syscall 0.4.1, redox_syscall 0.5.18, redox_syscall 0.9.2 | LICENSE |
| L0199 | MIT | renderdoc-sys 1.1.0 | LICENSE-MIT |
| L0200 | MIT | resvg 0.50.0, usvg 0.50.0 | LICENSE-MIT |
| L0201 | MIT | rgb 0.8.53 | LICENSE |
| L0202 | MIT | roxmltree 0.21.3 | LICENSE-MIT |
| L0203 | MIT | same-file 1.0.6, winapi-util 0.1.11 | LICENSE-MIT |
| L0204 | MIT | scopeguard 1.2.0 | LICENSE-MIT |
| L0205 | MIT | secret-service 5.2.0 | LICENSE-MIT |
| L0206 | MIT | security-framework 3.7.0, security-framework-sys 2.17.0 | LICENSE-MIT |
| L0207 | MIT | serde_spanned 1.1.3, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.13+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, toml_writer 1.2.0+spe… | LICENSE-MIT |
| L0208 | MIT | sha2 0.10.9 | LICENSE-MIT |
| L0209 | MIT | shlex 1.3.0, shlex 2.0.1 | LICENSE-MIT |
| L0210 | MIT | signal-hook-registry 1.4.8 | LICENSE-MIT |
| L0211 | MIT | simd-adler32 0.3.10 | LICENSE.md |
| L0212 | MIT | simplecss 0.2.2 | LICENSE-MIT |
| L0213 | MIT | siphasher 1.0.3 | generated fallback (MIT) |
| L0214 | MIT | slab 0.4.12 | LICENSE |
| L0215 | MIT | smallvec 1.16.6 | LICENSE-MIT |
| L0216 | MIT | smb2 0.44.0 | LICENSE-MIT |
| L0217 | MIT | smithay-clipboard 0.7.3 | LICENSE |
| L0218 | MIT | stable_deref_trait 1.2.1 | LICENSE-MIT |
| L0219 | MIT | static_assertions 1.1.0 | LICENSE-MIT |
| L0220 | MIT | strict-num 0.1.1 | LICENSE |
| L0221 | MIT | svgtypes 0.16.2, ttf-parser 0.25.1 | LICENSE-MIT |
| L0222 | MIT | synstructure 0.13.2 | LICENSE |
| L0223 | MIT | tar 0.4.47 | LICENSE-MIT |
| L0224 | MIT | tempfile 3.27.0 | LICENSE-MIT |
| L0225 | MIT | tiff 0.11.3 | LICENSE |
| L0226 | MIT | time 0.3.55, time-core 0.1.9, time-macros 0.2.32 | LICENSE-MIT |
| L0227 | MIT | tokio 1.54.2 | LICENSE |
| L0228 | MIT | tracing 0.1.44, tracing-attributes 0.1.31, tracing-core 0.1.36 | LICENSE |
| L0229 | MIT | trash 5.4.2 | LICENSE.txt |
| L0230 | MIT | tree_magic_mini 3.2.2 | LICENSE |
| L0231 | MIT | type-map 0.5.1 | LICENSE-MIT |
| L0232 | MIT | typenum 1.20.1 | LICENSE-MIT |
| L0233 | MIT | uds_windows 1.2.1 | LICENSE |
| L0234 | MIT | unicode-properties 0.1.5, unicode-segmentation 1.13.3, unicode-width 0.1.14 | LICENSE-MIT |
| L0235 | MIT | universal-hash 0.6.1 | LICENSE-MIT |
| L0236 | MIT | urlencoding 2.1.3 | LICENSE |
| L0237 | MIT | uuid 1.29.3 | LICENSE-MIT |
| L0238 | MIT | vcpkg 0.2.15 | LICENSE-MIT |
| L0239 | MIT | vello_common 0.4.0, vello_cpu 0.4.0 | LICENSE-MIT |
| L0240 | MIT | version_check 0.9.5 | LICENSE-MIT |
| L0241 | MIT | wayland-backend 0.3.17, wayland-client 0.31.15, wayland-cursor 0.31.14, wayland-protocols 0.32.13, wayland-protocols-experimental 20250721.0.1, wayland-proto… | LICENSE.txt |
| L0242 | MIT | wayland-protocols 0.32.13 | COPYING |
| L0243 | MIT | web-time 1.1.0 | LICENSE-MIT |
| L0244 | MIT | weezl 0.1.12 | LICENSE-MIT |
| L0245 | MIT | windows 0.54.0, windows 0.62.2, windows-collections 0.3.2, windows-core 0.54.0, windows-core 0.62.2, windows-future 0.3.2, windows-implement 0.60.2, windows-… | license-mit |
| L0246 | MIT | winnow 1.0.4 | LICENSE-MIT |
| L0247 | MIT | winresource 0.1.34 | LICENSE |
| L0248 | MIT | wl-clipboard-rs 0.9.5 | LICENSE-MIT |
| L0249 | MIT | x11rb 0.13.2, x11rb-protocol 0.13.2 | LICENSE-MIT |
| L0250 | MIT | xcursor 0.3.11 | LICENSE |
| L0251 | MIT | xkbcommon-dl 0.4.2 | LICENSE |
| L0252 | MIT | xkeysym 0.2.1 | LICENSE-MIT |
| L0253 | MIT | xml-rs 0.8.29 | LICENSE |
| L0254 | MIT | zbus 5.19.0, zbus_macros 5.19.0, zbus_names 4.3.5, zbus_xml 5.2.1, zvariant 5.15.1, zvariant_derive 5.15.1 | LICENSE |
| L0255 | MIT | zcheapstr 1.4.0 | LICENSE |
| L0256 | MIT | zerocopy 0.8.56, zerocopy-derive 0.8.56 | LICENSE-MIT |
| L0257 | MIT | zeroize 1.9.0 | LICENSE-MIT |
| L0258 | MIT | zip 2.4.2 | LICENSE |
| L0259 | MIT | zune-core 0.5.3, zune-jpeg 0.5.15 | LICENSE-MIT |
| L0260 | OFL-1.1 | epaint_default_fonts 0.38.0 | OFL.txt |
| L0261 | OFL-1.1 | PikoViewer UI (Sarasa Gothic SC Regular subset) bundled | SarasaGothicSC-LICENSE.txt |
| L0262 | Ubuntu-font-1.0 | epaint_default_fonts 0.38.0 | UFL.txt |
| L0263 | Unicode-3.0 | unicode-ident 1.0.24 | LICENSE-UNICODE |
| L0264 | Unicode-3.0 | unicode-properties 0.1.5 | LICENSE-UNICODE |
| L0265 | Unicode-3.0 | yoke 0.8.3, yoke-derive 0.8.2, zerofrom 0.1.8, zerofrom-derive 0.1.7 | LICENSE |
| L0266 | Zlib | foldhash 0.1.5, foldhash 0.2.0 | LICENSE |
| L0267 | Zlib | slotmap 1.1.1 | LICENSE |

---

Generated by `scripts/generate_third_party_notices.py` from `Cargo.lock` and bundled asset metadata. Re-run after updating dependencies or bundled assets.
