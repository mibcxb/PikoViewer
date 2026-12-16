# Third-Party Notices

PikoViewer (微图) is licensed under the **Apache License 2.0**. This file lists third-party Rust crates used by PikoViewer and the license texts that apply to them.

The inventory is generated from `Cargo.lock` (including build, development and cross-platform dependencies). For crates that offer a choice of licenses (`OR`), PikoViewer uses the permissive option(s) listed under **Selected licenses** below; GPL/LGPL alternatives are not elected. All full license and notice texts are bundled in [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt).

- Third-party packages: **561**
- Unique license/notice texts: **277**
- Packages with generated canonical fallback text: **67** (published crates that omit license files)

Selected license summary:

| Selected license | Packages |
|---|---:|
| MIT | 516 |
| Apache-2.0 | 28 |
| Unicode-3.0 | 6 |
| BSD-3-Clause | 5 |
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
| [arboard](https://github.com/1Password/arboard) | 3.7.0 | Clipboard image/text integration | `MIT OR Apache-2.0` | MIT | L0051 |
| [bzip2](https://github.com/trifectatechfoundation/bzip2-rs) | 0.6.1 | Pure-Rust bzip2 decompression for tar.bz2 | `MIT OR Apache-2.0` | MIT | L0068 |
| [cpal](https://github.com/rustaudio/cpal) | 0.15.3 | Cross-platform audio output | `Apache-2.0` | Apache-2.0 | L0003 |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.16 | Worker/channel communication | `MIT OR Apache-2.0` | MIT | L0092, L0016 |
| [dunce](https://gitlab.com/kornelski/dunce) | 1.0.5 | Windows path canonicalization | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0006 |
| [eframe](https://github.com/emilk/egui/tree/main/crates/eframe) | 0.38.0 | Application window and eframe runtime | `MIT OR Apache-2.0` | MIT | L0110 |
| [egui](https://github.com/emilk/egui) | 0.38.0 | Immediate-mode GUI framework | `MIT OR Apache-2.0` | MIT | L0110 |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | 0.8.44 | Legacy ZIP filename decoding (GBK/CP949 etc.) | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | MIT, BSD-3-Clause | L0112, L0025 |
| [flate2](https://github.com/rust-lang/flate2-rs) | 1.1.9 | Pure-Rust gzip decompression for tar.gz | `MIT OR Apache-2.0` | MIT | L0126 |
| [image](https://github.com/image-rs/image) | 0.25.10 | Image decoding and encoding | `MIT OR Apache-2.0` | MIT | L0122 |
| [kamadak-exif](https://github.com/kamadak/exif-rs) | 0.6.2 | EXIF metadata parsing | `BSD-2-Clause` | BSD-2-Clause | L0022 |
| [keyring](https://github.com/open-source-cooperative/keyring-rs) | 4.2.0 | Direct dependency | `MIT OR Apache-2.0` | MIT | L0049 |
| [lzma-rust2](https://github.com/hasenbanck/lzma-rust2/) | 0.26.1 | Pure-Rust xz decompression for tar.xz | `Apache-2.0` | Apache-2.0 | L0003 |
| [opener](https://github.com/Seeker14491/opener) | 0.8.5 | Open files/URLs with default applications | `MIT OR Apache-2.0` | MIT | L0047, L0193 |
| [resvg](https://github.com/linebender/resvg) | 0.50.0 | SVG rendering and icon rasterization | `Apache-2.0 OR MIT` | MIT | L0210 |
| [rusqlite](https://github.com/rusqlite/rusqlite) | 0.31.0 | SQLite thumbnail cache | `MIT` | MIT | L0154 |
| [serde](https://github.com/serde-rs/serde) | 1.0.229 | Settings/JSON serialization | `MIT OR Apache-2.0` | MIT | L0038 |
| [serde_json](https://github.com/serde-rs/json) | 1.0.157 | Settings and ffprobe JSON parsing | `MIT OR Apache-2.0` | MIT | L0038 |
| [sevenz-rust](https://github.com/dyz1990/sevenz-rust) | 0.6.1 | 7z archive reading | `Apache-2.0` | Apache-2.0 | L0003 |
| [sha2](https://github.com/RustCrypto/hashes) | 0.10.9 | Path/cache hashing | `MIT OR Apache-2.0` | MIT | L0218 |
| [smb2](https://github.com/vdavid/smb2) | 0.44.0 | Pure-Rust SMB2/3 client | `MIT OR Apache-2.0` | MIT | L0226 |
| [tar](https://github.com/composefs/tar-rs) | 0.4.47 | tar archive reading | `MIT OR Apache-2.0` | MIT | L0233 |
| [tempfile](https://github.com/Stebalien/tempfile) | 3.27.0 | Temporary files in tests (dev dependency) | `MIT OR Apache-2.0` | MIT | L0234 |
| [tokio](https://github.com/tokio-rs/tokio) | 1.54.2 | Async runtime for SMB I/O | `MIT` | MIT | L0237 |
| [trash](https://github.com/Byron/trash-rs) | 5.4.2 | Move files to the system trash | `MIT` | MIT | L0239 |
| [walkdir](https://github.com/BurntSushi/walkdir) | 2.5.0 | Recursive directory search | `Unlicense/MIT` | MIT | L0032, L0044 |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.59.0 | Windows platform APIs | `MIT OR Apache-2.0` | MIT | L0255 |
| [winresource](https://github.com/BenjaminRi/winresource) | 0.1.34 | Windows executable icon embedding (build script) | `MIT` | MIT | L0257 |
| [zip](https://github.com/zip-rs/zip2.git) | 2.4.2 | ZIP archive reading | `MIT` | MIT | L0268 |

## Runtime / bundled external components

- **FFmpeg / ffprobe** are optional external executables invoked at runtime for video/audio decoding; they are not bundled or linked into PikoViewer. Users install FFmpeg separately under its own license (LGPL/GPL depending on the build).
- **SQLite** is embedded through `rusqlite` / `libsqlite3-sys` (`bundled` feature). SQLite is in the public domain; the Rust bindings are MIT licensed (see inventory).
- **Bundled fonts in `epaint_default_fonts`** (Hack, Ubuntu Light, and optional icon/emoji fonts) retain their OFL-1.1 / Ubuntu Font Licence texts, included below and in `THIRD_PARTY_LICENSES.txt`.

## All third-party packages

| Package | Version | Declared license | Selected license(s) | License texts |
|---|---|---|---|---|
| ab_glyph | 0.2.32 | `Apache-2.0` | Apache-2.0 | L0001 |
| ab_glyph_rasterizer | 0.1.10 | `Apache-2.0` | Apache-2.0 | L0001 |
| accesskit | 0.25.2 | `MIT OR Apache-2.0` | MIT | L0037 |
| accesskit_atspi_common | 0.21.2 | `MIT OR Apache-2.0` | MIT | L0037 |
| accesskit_consumer | 0.39.3 | `MIT OR Apache-2.0` | MIT | L0037 |
| accesskit_ios | 0.3.0 | `MIT OR Apache-2.0` | MIT | L0037 |
| accesskit_macos | 0.27.3 | `MIT OR Apache-2.0` | MIT | L0037 |
| accesskit_unix | 0.24.2 | `MIT OR Apache-2.0` | MIT | L0037 |
| accesskit_windows | 0.35.3 | `MIT OR Apache-2.0` | MIT | L0037 |
| accesskit_winit | 0.34.3 | `Apache-2.0` | Apache-2.0 | L0002 |
| adler2 | 2.0.1 | `0BSD OR MIT OR Apache-2.0` | MIT | L0038 |
| aead | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0039 |
| aes | 0.8.4 | `MIT OR Apache-2.0` | MIT | L0040 |
| aes | 0.9.4 | `MIT OR Apache-2.0` | MIT | L0041 |
| aes-gcm | 0.11.1 | `Apache-2.0 OR MIT` | MIT | L0042 |
| ahash | 0.8.12 | `MIT OR Apache-2.0` | MIT | L0043 |
| aho-corasick | 1.1.5 | `Unlicense OR MIT` | MIT | L0032, L0044 |
| alsa | 0.9.1 | `Apache-2.0/MIT` | MIT | L0045 |
| alsa-sys | 0.3.1 | `MIT` | MIT | L0046 |
| android-activity | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0047 |
| android-properties | 0.2.2 | `MIT` | MIT | L0048 |
| apple-native-keyring-store | 1.0.3 | `MIT OR Apache-2.0` | MIT | L0049 |
| arbitrary | 1.4.2 | `MIT OR Apache-2.0` | MIT | L0050 |
| arboard | 3.7.0 | `MIT OR Apache-2.0` | MIT | L0051 |
| arrayref | 0.3.9 | `BSD-2-Clause` | BSD-2-Clause | L0021 |
| arrayvec | 0.7.8 | `MIT OR Apache-2.0` | MIT | L0052 |
| as-raw-xcb-connection | 1.0.1 | `MIT OR Apache-2.0` | MIT | L0053 |
| async-broadcast | 0.7.2 | `MIT OR Apache-2.0` | MIT | L0054 |
| async-channel | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| async-executor | 1.14.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| async-io | 2.6.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| async-lock | 3.4.2 | `Apache-2.0 OR MIT` | MIT | L0038 |
| async-process | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| async-recursion | 1.1.1 | `MIT OR Apache-2.0` | MIT | L0038 |
| async-signal | 0.2.14 | `Apache-2.0 OR MIT` | MIT | L0038 |
| async-task | 4.7.1 | `Apache-2.0 OR MIT` | MIT | L0038 |
| async-trait | 0.1.92 | `MIT OR Apache-2.0` | MIT | L0038 |
| atomic-waker | 1.1.2 | `Apache-2.0 OR MIT` | MIT | L0038, L0017 |
| atspi | 0.29.0 | `Apache-2.0 OR MIT` | MIT | L0055 |
| atspi-common | 0.13.0 | `Apache-2.0 OR MIT` | MIT | L0055 |
| atspi-proxies | 0.13.0 | `Apache-2.0 OR MIT` | MIT | L0055 |
| autocfg | 1.5.1 | `Apache-2.0 OR MIT` | MIT | L0056 |
| bindgen | 0.72.1 | `BSD-3-Clause` | BSD-3-Clause | L0024 |
| bit-set | 0.10.0 | `Apache-2.0 OR MIT` | MIT | L0057 |
| bit-set | 0.6.0 | `MIT/Apache-2.0` | MIT | L0058 |
| bit-vec | 0.7.0 | `MIT/Apache-2.0` | MIT | L0058 |
| bit-vec | 0.9.1 | `Apache-2.0 OR MIT` | MIT | L0058 |
| bitflags | 1.3.2 | `MIT/Apache-2.0` | MIT | L0059 |
| bitflags | 2.13.1 | `MIT OR Apache-2.0` | MIT | L0059 |
| block-buffer | 0.10.4 | `MIT OR Apache-2.0` | MIT | L0060 |
| block-buffer | 0.12.2 | `MIT OR Apache-2.0` | MIT | L0061 |
| block-padding | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0061 |
| block2 | 0.5.1 | `MIT` | MIT | L0062 |
| block2 | 0.6.2 | `MIT` | MIT | L0063 |
| blocking | 1.6.2 | `Apache-2.0 OR MIT` | MIT | L0038 |
| bstr | 1.14.0 | `MIT OR Apache-2.0` | MIT | L0064 |
| bumpalo | 3.20.3 | `MIT OR Apache-2.0` | MIT | L0065 |
| bytemuck | 1.25.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0066 |
| bytemuck_derive | 1.12.0 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0066 |
| byteorder | 1.5.0 | `Unlicense OR MIT` | MIT | L0032, L0044 |
| byteorder-lite | 0.1.0 | `Unlicense OR MIT` | MIT | L0044 |
| bytes | 1.12.1 | `MIT` | MIT | L0067 |
| bzip2 | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0068 |
| bzip2 | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0068 |
| bzip2-sys | 0.1.13+1.0.8 | `MIT/Apache-2.0` | MIT | L0068 |
| calloop | 0.13.0 | `MIT` | MIT | L0069 |
| calloop | 0.14.4 | `MIT` | MIT | L0069 |
| calloop-wayland-source | 0.3.0 | `MIT` | MIT | L0070 |
| calloop-wayland-source | 0.4.1 | `MIT` | MIT | L0070 |
| cbc | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0071 |
| cc | 1.4.3 | `MIT OR Apache-2.0` | MIT | L0072 |
| ccm | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0073 |
| cesu8 | 1.1.0 | `Apache-2.0/MIT` | MIT | L0074 |
| cexpr | 0.6.0 | `Apache-2.0/MIT` | MIT | L0075 |
| cfg-if | 1.0.4 | `MIT OR Apache-2.0` | MIT | L0072 |
| cfg_aliases | 0.2.2 | `MIT` | MIT | L0077, L0076 |
| cgl | 0.3.2 | `MIT / Apache-2.0` | MIT | L0078 |
| chrono | 0.4.45 | `MIT OR Apache-2.0` | MIT | L0018 |
| cipher | 0.4.4 | `MIT OR Apache-2.0` | MIT | L0079 |
| cipher | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0080 |
| clang-sys | 1.9.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| clipboard-win | 5.4.1 | `BSL-1.0` | BSL-1.0 | L0029 |
| cmac | 0.8.0 | `MIT OR Apache-2.0` | MIT | L0081 |
| cmov | 0.5.4 | `Apache-2.0 OR MIT` | MIT | L0082 |
| codespan-reporting | 0.13.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| color | 0.3.3 | `Apache-2.0 OR MIT` | MIT | L0047 |
| color_quant | 1.1.0 | `MIT` | MIT | L0083 |
| combine | 4.6.7 | `MIT` | MIT | L0084 |
| concurrent-queue | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| const-oid | 0.10.3 | `Apache-2.0 OR MIT` | MIT | L0073 |
| constant_time_eq | 0.3.1 | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0004 |
| core-foundation | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0078 |
| core-foundation | 0.9.4 | `MIT OR Apache-2.0` | MIT | L0078 |
| core-foundation-sys | 0.8.7 | `MIT OR Apache-2.0` | MIT | L0078 |
| core-graphics | 0.23.2 | `MIT OR Apache-2.0` | MIT | L0078 |
| core-graphics-types | 0.1.3 | `MIT OR Apache-2.0` | MIT | L0078 |
| core_detect | 1.0.0 | `MIT/Apache-2.0` | MIT | L0085 |
| coreaudio-rs | 0.11.3 | `MIT/Apache-2.0` | MIT | L0086 |
| coreaudio-sys | 0.2.18 | `MIT` | MIT | L0086 |
| cpal | 0.15.3 | `Apache-2.0` | Apache-2.0 | L0003 |
| cpubits | 0.1.1 | `MIT OR Apache-2.0` | MIT | L0087 |
| cpufeatures | 0.2.17 | `MIT OR Apache-2.0` | MIT | L0088 |
| cpufeatures | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0073 |
| crc | 3.4.0 | `MIT OR Apache-2.0` | MIT | L0089 |
| crc-catalog | 2.5.0 | `MIT OR Apache-2.0` | MIT | L0090 |
| crc32fast | 1.5.0 | `MIT OR Apache-2.0` | MIT | L0091 |
| crossbeam-channel | 0.5.16 | `MIT OR Apache-2.0` | MIT | L0092, L0016 |
| crossbeam-utils | 0.8.22 | `MIT OR Apache-2.0` | MIT | L0092 |
| crunchy | 0.2.4 | `MIT` | MIT | L0093 |
| crypto-common | 0.1.7 | `MIT OR Apache-2.0` | MIT | L0094 |
| crypto-common | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0095 |
| ctr | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0071 |
| ctutils | 0.4.9 | `Apache-2.0 OR MIT` | MIT | L0096 |
| cursor-icon | 1.2.0 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0097 |
| dasp_sample | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0098 |
| data-url | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0099 |
| dbl | 0.5.0 | `MIT OR Apache-2.0` | MIT | L0061 |
| deflate64 | 0.1.12 | `MIT` | MIT | L0100 |
| deranged | 0.5.8 | `MIT OR Apache-2.0` | MIT | L0101 |
| derive_arbitrary | 1.4.2 | `MIT OR Apache-2.0` | MIT | L0050 |
| digest | 0.10.7 | `MIT OR Apache-2.0` | MIT | L0081 |
| digest | 0.11.3 | `MIT OR Apache-2.0` | MIT | L0102 |
| dispatch | 0.2.0 | `MIT` | MIT | L0103 |
| dispatch2 | 0.3.1 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0104 |
| displaydoc | 0.2.7 | `MIT OR Apache-2.0` | MIT | L0038 |
| dlib | 0.5.3 | `MIT` | MIT | L0105 |
| document-features | 0.2.12 | `MIT OR Apache-2.0` | MIT | L0106 |
| downcast-rs | 1.2.1 | `MIT/Apache-2.0` | MIT | L0107 |
| dpi | 0.1.2 | `Apache-2.0 AND MIT` | MIT, Apache-2.0 | L0005, L0108 |
| dunce | 1.0.5 | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0006 |
| ecolor | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0109 |
| eframe | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0110 |
| egui | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0110 |
| egui-wgpu | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0111 |
| egui-winit | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0110 |
| egui_glow | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0110 |
| either | 1.19.0 | `MIT OR Apache-2.0` | MIT | L0086 |
| emath | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0110 |
| encoding_rs | 0.8.44 | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | MIT, BSD-3-Clause | L0112, L0025 |
| endi | 1.1.1 | `MIT` | MIT | L0038 |
| enumflags2 | 0.7.12 | `MIT OR Apache-2.0` | MIT | L0113 |
| enumflags2_derive | 0.7.12 | `MIT OR Apache-2.0` | MIT | L0114 |
| epaint | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0110 |
| epaint_default_fonts | 0.38.0 | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | MIT, OFL-1.1, Ubuntu-font-1.0 | L0033, L0116, L0115, L0271, L0272 |
| equivalent | 1.0.2 | `Apache-2.0 OR MIT` | MIT | L0117 |
| errno | 0.3.14 | `MIT OR Apache-2.0` | MIT | L0118 |
| error-code | 3.4.0 | `BSL-1.0` | BSL-1.0 | L0030 |
| euclid | 0.22.14 | `MIT OR Apache-2.0` | MIT | L0078 |
| event-listener | 5.4.2 | `Apache-2.0 OR MIT` | MIT | L0038 |
| event-listener-strategy | 0.5.4 | `Apache-2.0 OR MIT` | MIT | L0038 |
| fallible-iterator | 0.3.0 | `MIT/Apache-2.0` | MIT | L0119 |
| fallible-streaming-iterator | 0.1.9 | `MIT/Apache-2.0` | MIT | L0120 |
| fastrand | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| fax | 0.2.7 | `MIT` | MIT | L0121 |
| fdeflate | 0.3.7 | `MIT OR Apache-2.0` | MIT | L0122 |
| fearless_simd | 1.3.0 | `Apache-2.0 OR MIT` | MIT | L0123 |
| fearless_simd_macros | 0.1.0 | `Apache-2.0 OR MIT` | MIT | L0124 |
| filetime | 0.2.29 | `MIT/Apache-2.0` | MIT | L0072 |
| filetime_creation | 0.2.0 | `MIT/Apache-2.0` | MIT | L0072 |
| find-msvc-tools | 0.1.11 | `MIT OR Apache-2.0` | MIT | L0072 |
| fixedbitset | 0.5.9 | `MIT OR Apache-2.0` | MIT | L0125 |
| flate2 | 1.1.9 | `MIT OR Apache-2.0` | MIT | L0126 |
| float-cmp | 0.9.0 | `MIT` | MIT | L0127 |
| foldhash | 0.1.5 | `Zlib` | Zlib | L0276 |
| foldhash | 0.2.0 | `Zlib` | Zlib | L0276 |
| font-types | 0.12.7 | `MIT OR Apache-2.0` | MIT | L0128 |
| foreign-types | 0.5.0 | `MIT/Apache-2.0` | MIT | L0129 |
| foreign-types-macros | 0.2.4 | `MIT/Apache-2.0` | MIT | L0129 |
| foreign-types-shared | 0.3.1 | `MIT/Apache-2.0` | MIT | L0129 |
| futures-core | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0130 |
| futures-io | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0130 |
| futures-lite | 2.6.1 | `Apache-2.0 OR MIT` | MIT | L0038, L0017 |
| futures-macro | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0130 |
| futures-task | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0130 |
| futures-util | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0130 |
| generic-array | 0.14.7 | `MIT` | MIT | L0131 |
| gethostname | 1.1.0 | `Apache-2.0` | Apache-2.0 | L0007 |
| getrandom | 0.3.4 | `MIT OR Apache-2.0` | MIT | L0132 |
| getrandom | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0133 |
| ghash | 0.6.0 | `Apache-2.0 OR MIT` | MIT | L0042 |
| gif | 0.14.2 | `MIT OR Apache-2.0` | MIT | L0134 |
| gl_generator | 0.14.0 | `Apache-2.0` | Apache-2.0 | L0008 |
| glifo | 0.5.0 | `Apache-2.0 OR MIT` | MIT | L0135 |
| glob | 0.3.4 | `MIT OR Apache-2.0` | MIT | L0059 |
| glow | 0.17.0 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0038 |
| glutin | 0.32.3 | `Apache-2.0` | Apache-2.0 | L0009 |
| glutin-winit | 0.5.0 | `MIT` | MIT | L0136 |
| glutin_egl_sys | 0.7.1 | `Apache-2.0` | Apache-2.0 | L0009 |
| glutin_glx_sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0009 |
| glutin_wgl_sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0009 |
| guillotiere | 0.7.0 | `MIT/Apache-2.0` | MIT | L0137 |
| half | 2.7.1 | `MIT OR Apache-2.0` | MIT | L0047 |
| harfrust | 0.15.0 | `MIT` | MIT | L0138 |
| hashbrown | 0.14.5 | `MIT OR Apache-2.0` | MIT | L0139 |
| hashbrown | 0.15.5 | `MIT OR Apache-2.0` | MIT | L0139 |
| hashbrown | 0.17.1 | `MIT OR Apache-2.0` | MIT | L0139 |
| hashlink | 0.9.1 | `MIT OR Apache-2.0` | MIT | L0140 |
| hermit-abi | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0038 |
| hex | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0141 |
| hkdf | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0142 |
| hmac | 0.12.1 | `MIT OR Apache-2.0` | MIT | L0081 |
| hmac | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0081 |
| hybrid-array | 0.4.16 | `MIT OR Apache-2.0` | MIT | L0082 |
| image | 0.25.10 | `MIT OR Apache-2.0` | MIT | L0122 |
| image-webp | 0.2.4 | `MIT OR Apache-2.0` | MIT | L0122 |
| imagesize | 0.15.0 | `MIT` | MIT | L0143 |
| indexmap | 2.14.0 | `Apache-2.0 OR MIT` | MIT | L0144 |
| inout | 0.1.4 | `MIT OR Apache-2.0` | MIT | L0145 |
| inout | 0.2.6 | `MIT OR Apache-2.0` | MIT | L0146 |
| itertools | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0086 |
| itertools | 0.15.0 | `MIT OR Apache-2.0` | MIT | L0086 |
| itoa | 1.0.19 | `MIT OR Apache-2.0` | MIT | L0038 |
| jiff | 1.1.1 | `Unlicense OR MIT` | MIT | L0032, L0044 |
| jiff-core | 1.1.1 | `Unlicense OR MIT` | MIT | L0032, L0044 |
| jiff-static | 1.1.1 | `Unlicense OR MIT` | MIT | L0032, L0044 |
| jni | 0.21.1 | `MIT/Apache-2.0` | MIT | L0147 |
| jni | 0.22.4 | `MIT OR Apache-2.0` | MIT | L0148 |
| jni-macros | 0.22.4 | `MIT OR Apache-2.0` | MIT | L0149 |
| jni-sys | 0.3.1 | `MIT OR Apache-2.0` | MIT | L0150 |
| jni-sys | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0150 |
| jni-sys-macros | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0151 |
| jobserver | 0.1.35 | `MIT OR Apache-2.0` | MIT | L0072 |
| js-sys | 0.3.104 | `MIT OR Apache-2.0` | MIT | L0072 |
| kamadak-exif | 0.6.2 | `BSD-2-Clause` | BSD-2-Clause | L0022 |
| keyring | 4.2.0 | `MIT OR Apache-2.0` | MIT | L0049 |
| keyring-core | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0049 |
| khronos_api | 3.1.0 | `Apache-2.0` | Apache-2.0 | L0010 |
| kurbo | 0.13.1 | `Apache-2.0 OR MIT` | MIT | L0123 |
| libbz2-rs-sys | 0.2.8 | `bzip2-1.0.6` | bzip2-1.0.6 | L0028 |
| libc | 0.2.189 | `MIT OR Apache-2.0` | MIT | L0152 |
| libloading | 0.8.9 | `ISC` | ISC | L0031 |
| libm | 0.2.16 | `MIT` | MIT | L0019 |
| libredox | 0.1.20 | `MIT` | MIT | L0153 |
| libsqlite3-sys | 0.28.0 | `MIT` | MIT | L0154 |
| linebender_resource_handle | 0.1.1 | `Apache-2.0 OR MIT` | MIT | L0047 |
| linux-raw-sys | 0.12.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0038 |
| linux-raw-sys | 0.4.15 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0038 |
| litrs | 1.0.0 | `MIT OR Apache-2.0` | MIT | L0155 |
| lock_api | 0.4.14 | `MIT OR Apache-2.0` | MIT | L0156 |
| log | 0.4.35 | `MIT OR Apache-2.0` | MIT | L0059 |
| lz4rip | 0.12.20 | `MIT` | MIT | L0157 |
| lz4rip-core | 0.7.2 | `MIT` | MIT | L0157 |
| lz4rip-decode | 0.11.8 | `MIT` | MIT | L0157 |
| lz4rip-encode | 0.10.27 | `MIT` | MIT | L0157 |
| lzma-rs | 0.3.0 | `MIT` | MIT | L0158 |
| lzma-rust | 0.1.7 | `Apache-2.0` | Apache-2.0 | L0011 |
| lzma-rust2 | 0.26.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| lzma-sys | 0.1.20 | `MIT/Apache-2.0` | MIT | L0159 |
| mach2 | 0.4.3 | `BSD-2-Clause OR MIT OR Apache-2.0` | MIT | L0160 |
| md-5 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0161 |
| md4 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0162 |
| memchr | 2.8.3 | `Unlicense OR MIT` | MIT | L0032, L0044 |
| memmap2 | 0.9.11 | `MIT OR Apache-2.0` | MIT | L0163 |
| memoffset | 0.9.1 | `MIT` | MIT | L0164 |
| minimal-lexical | 0.2.1 | `MIT/Apache-2.0` | MIT | L0038 |
| miniz_oxide | 0.8.9 | `MIT OR Zlib OR Apache-2.0` | MIT | L0165, L0166 |
| mio | 1.2.4 | `MIT` | MIT | L0167 |
| moxcms | 0.8.1 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 | L0012 |
| multiversion_no_op | 1.0.0 | `Apache-2.0 OR MIT` | MIT | L0112 |
| mutate_once | 0.1.2 | `BSD-2-Clause` | BSD-2-Clause | L0023 |
| naga | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0168 |
| naga-types | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0168 |
| ndk | 0.8.0 | `MIT OR Apache-2.0` | MIT | L0169 |
| ndk | 0.9.0 | `MIT OR Apache-2.0` | MIT | L0169 |
| ndk-context | 0.1.1 | `MIT OR Apache-2.0` | MIT | L0170 |
| ndk-sys | 0.5.0+25.2.9519653 | `MIT OR Apache-2.0` | MIT | L0170 |
| ndk-sys | 0.6.0+11769913 | `MIT OR Apache-2.0` | MIT | L0170 |
| nohash-hasher | 0.2.0 | `Apache-2.0 OR MIT` | MIT | L0171 |
| nom | 7.1.3 | `MIT` | MIT | L0172 |
| nom | 8.0.0 | `MIT` | MIT | L0172 |
| normpath | 1.5.2 | `MIT OR Apache-2.0` | MIT | L0173, L0020 |
| nt-time | 0.8.1 | `Apache-2.0 OR MIT` | MIT | L0174 |
| num | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0059 |
| num-bigint | 0.4.8 | `MIT OR Apache-2.0` | MIT | L0059 |
| num-complex | 0.4.6 | `MIT OR Apache-2.0` | MIT | L0059 |
| num-conv | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0175 |
| num-derive | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0059 |
| num-integer | 0.1.47 | `MIT OR Apache-2.0` | MIT | L0059 |
| num-iter | 0.1.46 | `MIT OR Apache-2.0` | MIT | L0059 |
| num-rational | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0059 |
| num-traits | 0.2.19 | `MIT OR Apache-2.0` | MIT | L0059 |
| num_enum | 0.7.6 | `BSD-3-Clause OR MIT OR Apache-2.0` | MIT | L0038 |
| num_enum_derive | 0.7.6 | `BSD-3-Clause OR MIT OR Apache-2.0` | MIT | L0038 |
| objc-sys | 0.3.5 | `MIT` | MIT | L0063 |
| objc2 | 0.5.2 | `MIT` | MIT | L0062 |
| objc2 | 0.6.5 | `MIT` | MIT | L0063 |
| objc2-app-kit | 0.2.2 | `MIT` | MIT | L0176 |
| objc2-app-kit | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0176 |
| objc2-cloud-kit | 0.2.2 | `MIT` | MIT | L0177 |
| objc2-contacts | 0.2.2 | `MIT` | MIT | L0178 |
| objc2-core-data | 0.2.2 | `MIT` | MIT | L0179 |
| objc2-core-foundation | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0180 |
| objc2-core-graphics | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0181 |
| objc2-core-image | 0.2.2 | `MIT` | MIT | L0182 |
| objc2-core-location | 0.2.2 | `MIT` | MIT | L0183 |
| objc2-encode | 4.1.0 | `MIT` | MIT | L0063 |
| objc2-foundation | 0.2.2 | `MIT` | MIT | L0184 |
| objc2-foundation | 0.3.2 | `MIT` | MIT | L0184 |
| objc2-io-surface | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0185 |
| objc2-link-presentation | 0.2.2 | `MIT` | MIT | L0186 |
| objc2-metal | 0.2.2 | `MIT` | MIT | L0187 |
| objc2-quartz-core | 0.2.2 | `MIT` | MIT | L0188 |
| objc2-symbols | 0.2.2 | `MIT` | MIT | L0189 |
| objc2-ui-kit | 0.2.2 | `MIT` | MIT | L0190 |
| objc2-ui-kit | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0190 |
| objc2-uniform-type-identifiers | 0.2.2 | `MIT` | MIT | L0191 |
| objc2-user-notifications | 0.2.2 | `MIT` | MIT | L0192 |
| oboe | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0013 |
| oboe-sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0013 |
| once_cell | 1.21.4 | `MIT OR Apache-2.0` | MIT | L0038 |
| opener | 0.8.5 | `MIT OR Apache-2.0` | MIT | L0047, L0193 |
| orbclient | 0.3.55 | `MIT` | MIT | L0194 |
| ordered-stream | 0.2.0 | `MIT OR Apache-2.0` | MIT | L0038 |
| os_pipe | 1.2.4 | `MIT` | MIT | L0195 |
| owned_ttf_parser | 0.25.1 | `Apache-2.0` | Apache-2.0 | L0001 |
| parking | 2.2.1 | `Apache-2.0 OR MIT` | MIT | L0038, L0014 |
| parking_lot | 0.12.5 | `MIT OR Apache-2.0` | MIT | L0156 |
| parking_lot_core | 0.9.12 | `MIT OR Apache-2.0` | MIT | L0156 |
| pbkdf2 | 0.12.2 | `MIT OR Apache-2.0` | MIT | L0196 |
| pbkdf2 | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0196 |
| peniko | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0123 |
| percent-encoding | 2.3.2 | `MIT OR Apache-2.0` | MIT | L0099 |
| petgraph | 0.8.3 | `MIT OR Apache-2.0` | MIT | L0034, L0086 |
| phf | 0.14.0 | `MIT` | MIT | L0197 |
| phf_generator | 0.14.0 | `MIT` | MIT | L0197 |
| phf_macros | 0.14.0 | `MIT` | MIT | L0197 |
| phf_shared | 0.14.0 | `MIT` | MIT | L0197 |
| pico-args | 0.5.0 | `MIT` | MIT | L0198 |
| pin-project | 1.1.13 | `Apache-2.0 OR MIT` | MIT | L0038 |
| pin-project-internal | 1.1.13 | `Apache-2.0 OR MIT` | MIT | L0038 |
| pin-project-lite | 0.2.17 | `Apache-2.0 OR MIT` | MIT | L0038 |
| piper | 0.2.5 | `MIT OR Apache-2.0` | MIT | L0038 |
| pkg-config | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0072 |
| plain | 0.2.3 | `MIT/Apache-2.0` | MIT | L0199 |
| png | 0.18.1 | `MIT OR Apache-2.0` | MIT | L0200 |
| polling | 3.11.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| polycool | 0.4.0 | `MIT OR Apache-2.0` | MIT | L0123 |
| polyval | 0.7.3 | `Apache-2.0 OR MIT` | MIT | L0042 |
| portable-atomic | 1.15.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| portable-atomic-util | 0.2.8 | `Apache-2.0 OR MIT` | MIT | L0038 |
| powerfmt | 0.2.0 | `MIT OR Apache-2.0` | MIT | L0201 |
| proc-macro-crate | 3.5.0 | `MIT OR Apache-2.0` | MIT | L0038 |
| proc-macro2 | 1.0.107 | `MIT OR Apache-2.0` | MIT | L0038 |
| profiling | 1.0.18 | `MIT OR Apache-2.0` | MIT | L0202 |
| pxfm | 0.1.30 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 | L0012 |
| quick-error | 2.0.1 | `MIT/Apache-2.0` | MIT | L0203 |
| quick-xml | 0.41.0 | `MIT` | MIT | L0204 |
| quote | 1.0.47 | `MIT OR Apache-2.0` | MIT | L0038 |
| r-efi | 5.3.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | MIT | L0205 |
| r-efi | 6.0.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | MIT | L0205 |
| rand_core | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0206 |
| raw-window-handle | 0.6.2 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0207 |
| read-fonts | 0.46.0 | `MIT OR Apache-2.0` | MIT | L0128 |
| redox_syscall | 0.4.1 | `MIT` | MIT | L0208 |
| redox_syscall | 0.5.18 | `MIT` | MIT | L0208 |
| redox_syscall | 0.9.2 | `MIT` | MIT | L0208 |
| regex | 1.13.2 | `MIT OR Apache-2.0` | MIT | L0059 |
| regex-automata | 0.4.19 | `MIT OR Apache-2.0` | MIT | L0059 |
| regex-syntax | 0.8.12 | `MIT OR Apache-2.0` | MIT | L0059 |
| renderdoc-sys | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0209 |
| resvg | 0.50.0 | `Apache-2.0 OR MIT` | MIT | L0210 |
| rgb | 0.8.53 | `MIT` | MIT | L0211 |
| roxmltree | 0.21.3 | `MIT OR Apache-2.0` | MIT | L0212 |
| rusqlite | 0.31.0 | `MIT` | MIT | L0154 |
| rustc-hash | 1.1.0 | `Apache-2.0/MIT` | MIT | L0038 |
| rustc-hash | 2.1.3 | `Apache-2.0 OR MIT` | MIT | L0038 |
| rustc_version | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0156 |
| rustix | 0.38.44 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0038 |
| rustix | 1.1.4 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0038 |
| rustversion | 1.0.23 | `MIT OR Apache-2.0` | MIT | L0038 |
| same-file | 1.0.6 | `Unlicense/MIT` | MIT | L0032, L0213 |
| scoped-tls | 1.0.1 | `MIT/Apache-2.0` | MIT | L0072 |
| scopeguard | 1.2.0 | `MIT OR Apache-2.0` | MIT | L0214 |
| secret-service | 5.2.0 | `MIT OR Apache-2.0` | MIT | L0215 |
| security-framework | 3.7.0 | `MIT OR Apache-2.0` | MIT | L0216 |
| security-framework-sys | 2.17.0 | `MIT OR Apache-2.0` | MIT | L0216 |
| self_cell | 1.3.0 | `Apache-2.0 OR GPL-2.0-only` | Apache-2.0 | L0003 |
| semver | 1.0.28 | `MIT OR Apache-2.0` | MIT | L0038 |
| send_wrapper | 0.6.0 | `MIT/Apache-2.0` | MIT | L0038 |
| serde | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0038 |
| serde_core | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0038 |
| serde_derive | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0038 |
| serde_json | 1.0.157 | `MIT OR Apache-2.0` | MIT | L0038 |
| serde_repr | 0.1.21 | `MIT OR Apache-2.0` | MIT | L0038 |
| serde_spanned | 1.1.3 | `MIT OR Apache-2.0` | MIT | L0217 |
| sevenz-rust | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| sha1 | 0.10.7 | `MIT OR Apache-2.0` | MIT | L0218 |
| sha1 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0161 |
| sha2 | 0.10.9 | `MIT OR Apache-2.0` | MIT | L0218 |
| sha2 | 0.11.3 | `MIT OR Apache-2.0` | MIT | L0161 |
| shlex | 1.3.0 | `MIT OR Apache-2.0` | MIT | L0219 |
| shlex | 2.0.1 | `MIT OR Apache-2.0` | MIT | L0219 |
| signal-hook-registry | 1.4.8 | `MIT OR Apache-2.0` | MIT | L0220 |
| simd-adler32 | 0.3.10 | `MIT` | MIT | L0221 |
| simd_cesu8 | 1.2.0 | `Apache-2.0 OR MIT` | MIT | L0038 |
| simdutf8 | 0.1.5 | `MIT OR Apache-2.0` | MIT | L0047 |
| simplecss | 0.2.2 | `Apache-2.0 OR MIT` | MIT | L0222 |
| siphasher | 1.0.3 | `MIT/Apache-2.0` | MIT | L0223 |
| skrifa | 0.49.0 | `MIT OR Apache-2.0` | MIT | L0128 |
| slab | 0.4.12 | `MIT` | MIT | L0224 |
| slotmap | 1.1.1 | `Zlib` | Zlib | L0277 |
| smallvec | 1.16.6 | `MIT OR Apache-2.0` | MIT | L0225 |
| smb2 | 0.44.0 | `MIT OR Apache-2.0` | MIT | L0226 |
| smithay-client-toolkit | 0.19.2 | `MIT` | MIT | L0069 |
| smithay-client-toolkit | 0.20.0 | `MIT` | MIT | L0069 |
| smithay-clipboard | 0.7.3 | `MIT` | MIT | L0227 |
| smol_str | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0038 |
| socket2 | 0.6.5 | `MIT OR Apache-2.0` | MIT | L0072 |
| stable_deref_trait | 1.2.1 | `MIT OR Apache-2.0` | MIT | L0228 |
| static_assertions | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0229 |
| strict-num | 0.1.1 | `MIT` | MIT | L0230 |
| subtle | 2.6.1 | `BSD-3-Clause` | BSD-3-Clause | L0026 |
| svgtypes | 0.16.2 | `Apache-2.0 OR MIT` | MIT | L0231 |
| syn | 2.0.119 | `MIT OR Apache-2.0` | MIT | L0038 |
| syn | 3.0.10 | `MIT OR Apache-2.0` | MIT | L0038 |
| synstructure | 0.13.2 | `MIT` | MIT | L0232 |
| tar | 0.4.47 | `MIT OR Apache-2.0` | MIT | L0233 |
| tempfile | 3.27.0 | `MIT OR Apache-2.0` | MIT | L0234 |
| thiserror | 1.0.69 | `MIT OR Apache-2.0` | MIT | L0038 |
| thiserror | 2.0.20 | `MIT OR Apache-2.0` | MIT | L0038 |
| thiserror-impl | 1.0.69 | `MIT OR Apache-2.0` | MIT | L0038 |
| thiserror-impl | 2.0.20 | `MIT OR Apache-2.0` | MIT | L0038 |
| tiff | 0.11.3 | `MIT` | MIT | L0235 |
| time | 0.3.55 | `MIT OR Apache-2.0` | MIT | L0236 |
| time-core | 0.1.9 | `MIT OR Apache-2.0` | MIT | L0236 |
| time-macros | 0.2.32 | `MIT OR Apache-2.0` | MIT | L0236 |
| tiny-skia | 0.12.0 | `BSD-3-Clause` | BSD-3-Clause | L0027 |
| tiny-skia-path | 0.12.0 | `BSD-3-Clause` | BSD-3-Clause | L0027 |
| tokio | 1.54.2 | `MIT` | MIT | L0237 |
| toml | 1.2.3+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0217 |
| toml_datetime | 1.1.3+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0217 |
| toml_edit | 0.25.13+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0217 |
| toml_parser | 1.1.7+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0217 |
| toml_writer | 1.2.0+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0217 |
| tracing | 0.1.44 | `MIT` | MIT | L0238 |
| tracing-attributes | 0.1.31 | `MIT` | MIT | L0238 |
| tracing-core | 0.1.36 | `MIT` | MIT | L0238 |
| trash | 5.4.2 | `MIT` | MIT | L0239 |
| tree_magic_mini | 3.2.2 | `MIT` | MIT | L0240 |
| ttf-parser | 0.25.1 | `MIT OR Apache-2.0` | MIT | L0231 |
| type-map | 0.5.1 | `MIT/Apache-2.0` | MIT | L0241 |
| typenum | 1.20.1 | `MIT OR Apache-2.0` | MIT | L0035, L0242 |
| uds_windows | 1.2.1 | `MIT` | MIT | L0243 |
| unicode-general-category | 1.1.0 | `Apache-2.0` | Apache-2.0 | L0005 |
| unicode-ident | 1.0.24 | `(MIT OR Apache-2.0) AND Unicode-3.0` | MIT, Unicode-3.0 | L0038, L0273 |
| unicode-properties | 0.1.5 | `(MIT OR Apache-2.0) AND Unicode-3.0` | MIT, Unicode-3.0 | L0244, L0274 |
| unicode-segmentation | 1.13.3 | `MIT OR Apache-2.0` | MIT | L0244 |
| unicode-width | 0.1.14 | `MIT OR Apache-2.0` | MIT | L0244 |
| universal-hash | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0245 |
| urlencoding | 2.1.3 | `MIT` | MIT | L0246 |
| usvg | 0.50.0 | `Apache-2.0 OR MIT` | MIT | L0210 |
| uuid | 1.29.3 | `Apache-2.0 OR MIT` | MIT | L0247 |
| vcpkg | 0.2.15 | `MIT/Apache-2.0` | MIT | L0248 |
| vello_common | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0249 |
| vello_cpu | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0249 |
| version_check | 0.9.5 | `MIT/Apache-2.0` | MIT | L0250 |
| walkdir | 2.5.0 | `Unlicense/MIT` | MIT | L0032, L0044 |
| wasi | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0038 |
| wasip2 | 1.0.4+wasi-0.2.12 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0038 |
| wasm-bindgen | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0072 |
| wasm-bindgen-futures | 0.4.77 | `MIT OR Apache-2.0` | MIT | L0072 |
| wasm-bindgen-macro | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0072 |
| wasm-bindgen-macro-support | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0072 |
| wasm-bindgen-shared | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0072 |
| wayland-backend | 0.3.17 | `MIT` | MIT | L0251 |
| wayland-client | 0.31.15 | `MIT` | MIT | L0251 |
| wayland-csd-frame | 0.3.0 | `MIT` | MIT | L0097 |
| wayland-cursor | 0.31.14 | `MIT` | MIT | L0251 |
| wayland-protocols | 0.32.13 | `MIT` | MIT | L0251, L0252 |
| wayland-protocols-experimental | 20250721.0.1 | `MIT` | MIT | L0251 |
| wayland-protocols-misc | 0.3.12 | `MIT` | MIT | L0251 |
| wayland-protocols-plasma | 0.3.12 | `MIT` | MIT | L0251 |
| wayland-protocols-wlr | 0.3.12 | `MIT` | MIT | L0251 |
| wayland-scanner | 0.31.11 | `MIT` | MIT | L0251 |
| wayland-sys | 0.31.11 | `MIT` | MIT | L0251 |
| web-sys | 0.3.104 | `MIT OR Apache-2.0` | MIT | L0072 |
| web-time | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0253 |
| weezl | 0.1.12 | `MIT OR Apache-2.0` | MIT | L0254 |
| wgpu | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0168 |
| wgpu-core | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0168 |
| wgpu-core-deps-windows-linux-android | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0168 |
| wgpu-hal | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0168 |
| wgpu-naga-bridge | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0168 |
| wgpu-types | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0168 |
| winapi-util | 0.1.11 | `Unlicense OR MIT` | MIT | L0032, L0213 |
| windows | 0.54.0 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows | 0.62.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-collections | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-core | 0.54.0 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-core | 0.62.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-future | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-implement | 0.60.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-interface | 0.59.3 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-link | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-native-keyring-store | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0049 |
| windows-numerics | 0.3.1 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-result | 0.1.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-result | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-strings | 0.5.1 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-sys | 0.45.0 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-sys | 0.52.0 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-sys | 0.59.0 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-sys | 0.61.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-targets | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-targets | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows-threading | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_aarch64_gnullvm | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_aarch64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_aarch64_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_aarch64_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_i686_gnu | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_i686_gnu | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_i686_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_i686_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_i686_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_x86_64_gnu | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_x86_64_gnu | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_x86_64_gnullvm | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_x86_64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_x86_64_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0255 |
| windows_x86_64_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0255 |
| winit | 0.30.13 | `Apache-2.0` | Apache-2.0 | L0005 |
| winnow | 1.0.4 | `MIT` | MIT | L0256 |
| winresource | 0.1.34 | `MIT` | MIT | L0257 |
| wit-bindgen | 0.57.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0038 |
| wl-clipboard-rs | 0.9.5 | `MIT OR Apache-2.0` | MIT | L0258 |
| x11-dl | 2.21.0 | `MIT` | MIT | L0038 |
| x11rb | 0.13.2 | `MIT OR Apache-2.0` | MIT | L0259 |
| x11rb-protocol | 0.13.2 | `MIT OR Apache-2.0` | MIT | L0259 |
| xcursor | 0.3.11 | `MIT` | MIT | L0260 |
| xkbcommon-dl | 0.4.2 | `MIT` | MIT | L0261 |
| xkeysym | 0.2.1 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0262 |
| xml-rs | 0.8.29 | `MIT` | MIT | L0263 |
| xz2 | 0.1.7 | `MIT/Apache-2.0` | MIT | L0159 |
| yoke | 0.8.3 | `Unicode-3.0` | Unicode-3.0 | L0275 |
| yoke-derive | 0.8.2 | `Unicode-3.0` | Unicode-3.0 | L0275 |
| zbus | 5.19.0 | `MIT` | MIT | L0264 |
| zbus-lockstep | 0.5.2 | `MIT` | MIT | L0038 |
| zbus-lockstep-macros | 0.5.2 | `MIT` | MIT | L0038 |
| zbus-secret-service-keyring-store | 1.0.1 | `MIT OR Apache-2.0` | MIT | L0049 |
| zbus_macros | 5.19.0 | `MIT` | MIT | L0264 |
| zbus_names | 4.3.5 | `MIT` | MIT | L0264 |
| zbus_xml | 5.2.1 | `MIT` | MIT | L0264 |
| zcheapstr | 1.4.0 | `MIT` | MIT | L0265 |
| zerocopy | 0.8.56 | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT | L0266 |
| zerocopy-derive | 0.8.56 | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT | L0266 |
| zerofrom | 0.1.8 | `Unicode-3.0` | Unicode-3.0 | L0275 |
| zerofrom-derive | 0.1.7 | `Unicode-3.0` | Unicode-3.0 | L0275 |
| zeroize | 1.9.0 | `Apache-2.0 OR MIT` | MIT | L0267 |
| zeroize_derive | 1.5.0 | `Apache-2.0 OR MIT` | MIT | L0042 |
| zip | 2.4.2 | `MIT` | MIT | L0268 |
| zmij | 1.0.23 | `MIT` | MIT | L0038 |
| zopfli | 0.8.3 | `Apache-2.0` | Apache-2.0 | L0015 |
| zstd | 0.13.3 | `MIT` | MIT | L0269 |
| zstd-safe | 7.2.4 | `MIT OR Apache-2.0` | MIT | L0036, L0269 |
| zstd-sys | 2.0.16+zstd.1.5.7 | `MIT/Apache-2.0` | MIT | L0036, L0269 |
| zune-core | 0.5.3 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0270 |
| zune-jpeg | 0.5.15 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0270 |
| zvariant | 5.15.1 | `MIT` | MIT | L0264 |
| zvariant_derive | 5.15.1 | `MIT` | MIT | L0264 |
| zvariant_utils | 4.2.0 | `MIT` | MIT | L0038 |

## Notice files and attributions

The following packages ship additional notice/attribution files (full text in `THIRD_PARTY_LICENSES.txt`):

- **atomic-waker 1.1.2** — L0017
- **cfg_aliases 0.2.2** — L0076
- **crossbeam-channel 0.5.16** — L0016
- **futures-lite 2.6.1** — L0017
- **normpath 1.5.2** — L0020
- **opener 0.8.5** — L0193
- **parking 2.2.1** — L0014

## Text index

| ID | License / notice kind | Used by | Source file |
|---|---|---|---|
| L0001 | Apache-2.0 | ab_glyph 0.2.32, ab_glyph_rasterizer 0.1.10, owned_ttf_parser 0.25.1 | LICENSE |
| L0002 | Apache-2.0 | accesskit_winit 0.34.3 | generated fallback (Apache-2.0) |
| L0003 | Apache-2.0 | clang-sys 1.9.1, codespan-reporting 0.13.1, cpal 0.15.3, lzma-rust2 0.26.1, self_cell 1.3.0, sevenz-rust 0.6.1 | LICENSE, LICENSE-APACHE, LICENSE.txt |
| L0004 | Apache-2.0 | constant_time_eq 0.3.1 | LICENSE-APACHE |
| L0005 | Apache-2.0 | dpi 0.1.2, unicode-general-category 1.1.0, winit 0.30.13 | LICENSE |
| L0006 | Apache-2.0 | dunce 1.0.5 | generated fallback (Apache-2.0) |
| L0007 | Apache-2.0 | gethostname 1.1.0 | LICENSE |
| L0008 | Apache-2.0 | gl_generator 0.14.0 | generated fallback (Apache-2.0) |
| L0009 | Apache-2.0 | glutin 0.32.3, glutin_egl_sys 0.7.1, glutin_glx_sys 0.6.1, glutin_wgl_sys 0.6.1 | LICENSE |
| L0010 | Apache-2.0 | khronos_api 3.1.0 | generated fallback (Apache-2.0) |
| L0011 | Apache-2.0 | lzma-rust 0.1.7 | generated fallback (Apache-2.0) |
| L0012 | Apache-2.0 | moxcms 0.8.1, pxfm 0.1.30 | LICENSE-APACHE.md |
| L0013 | Apache-2.0 | oboe 0.6.1, oboe-sys 0.6.1 | generated fallback (Apache-2.0) |
| L0014 | Apache-2.0 | parking 2.2.1 | LICENSE-THIRD-PARTY |
| L0015 | Apache-2.0 | zopfli 0.8.3 | COPYING |
| L0016 | Apache-2.0, BSD-3-Clause, MIT | crossbeam-channel 0.5.16 | LICENSE-THIRD-PARTY |
| L0017 | Apache-2.0, MIT | atomic-waker 1.1.2, futures-lite 2.6.1 | LICENSE-THIRD-PARTY |
| L0018 | Apache-2.0, MIT | chrono 0.4.45 | LICENSE.txt |
| L0019 | Apache-2.0, MIT | libm 0.2.16 | LICENSE.txt |
| L0020 | Apache-2.0, MIT | normpath 1.5.2 | LICENSE-THIRD-PARTY |
| L0021 | BSD-2-Clause | arrayref 0.3.9 | LICENSE |
| L0022 | BSD-2-Clause | kamadak-exif 0.6.2 | LICENSE |
| L0023 | BSD-2-Clause | mutate_once 0.1.2 | LICENSE |
| L0024 | BSD-3-Clause | bindgen 0.72.1 | LICENSE |
| L0025 | BSD-3-Clause | encoding_rs 0.8.44 | LICENSE-WHATWG |
| L0026 | BSD-3-Clause | subtle 2.6.1 | LICENSE |
| L0027 | BSD-3-Clause | tiny-skia 0.12.0, tiny-skia-path 0.12.0 | LICENSE |
| L0028 | BSD-3-Clause, Zlib, bzip2-1.0.6 | libbz2-rs-sys 0.2.8 | LICENSE |
| L0029 | BSL-1.0 | clipboard-win 5.4.1 | generated fallback (BSL-1.0) |
| L0030 | BSL-1.0 | error-code 3.4.0 | LICENSE |
| L0031 | ISC | libloading 0.8.9 | LICENSE |
| L0032 | License | aho-corasick 1.1.5, byteorder 1.5.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.3, same-file 1.0.6, walkdir 2.5.0, winapi-util 0.1.11 | COPYING |
| L0033 | License | epaint_default_fonts 0.38.0 | egui-icons.txt |
| L0034 | License | petgraph 0.8.3 | LICENSE.md |
| L0035 | License | typenum 1.20.1 | LICENSE |
| L0036 | License | zstd-safe 7.2.4, zstd-sys 2.0.16+zstd.1.5.7 | LICENSE |
| L0037 | MIT | accesskit 0.25.2, accesskit_atspi_common 0.21.2, accesskit_consumer 0.39.3, accesskit_ios 0.3.0, accesskit_macos 0.27.3, accesskit_unix 0.24.2, accesskit_win… | generated fallback (MIT) |
| L0038 | MIT | adler2 2.0.1, async-channel 2.5.0, async-executor 1.14.0, async-io 2.6.0, async-lock 3.4.2, async-process 2.5.0, async-recursion 1.1.1, async-signal 0.2.14, … | LICENSE, LICENSE-MIT, LICENSE-MIT.txt |
| L0039 | MIT | aead 0.6.1 | LICENSE-MIT |
| L0040 | MIT | aes 0.8.4 | LICENSE-MIT |
| L0041 | MIT | aes 0.9.4 | LICENSE-MIT |
| L0042 | MIT | aes-gcm 0.11.1, ghash 0.6.0, polyval 0.7.3, zeroize_derive 1.5.0 | LICENSE-MIT |
| L0043 | MIT | ahash 0.8.12 | LICENSE-MIT |
| L0044 | MIT | aho-corasick 1.1.5, byteorder 1.5.0, byteorder-lite 0.1.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.3, walkdir 2.5.0 | LICENSE-MIT |
| L0045 | MIT | alsa 0.9.1 | LICENSE-MIT |
| L0046 | MIT | alsa-sys 0.3.1 | LICENSE |
| L0047 | MIT | android-activity 0.6.1, color 0.3.3, half 2.7.1, linebender_resource_handle 0.1.1, opener 0.8.5, simdutf8 0.1.5 | LICENSE-MIT |
| L0048 | MIT | android-properties 0.2.2 | LICENSE |
| L0049 | MIT | apple-native-keyring-store 1.0.3, keyring 4.2.0, keyring-core 1.1.0, windows-native-keyring-store 1.1.0, zbus-secret-service-keyring-store 1.0.1 | LICENSE-MIT |
| L0050 | MIT | arbitrary 1.4.2, derive_arbitrary 1.4.2 | LICENSE-MIT |
| L0051 | MIT | arboard 3.7.0 | LICENSE-MIT.txt |
| L0052 | MIT | arrayvec 0.7.8 | LICENSE-MIT |
| L0053 | MIT | as-raw-xcb-connection 1.0.1 | LICENSE-MIT |
| L0054 | MIT | async-broadcast 0.7.2 | LICENSE-MIT |
| L0055 | MIT | atspi 0.29.0, atspi-common 0.13.0, atspi-proxies 0.13.0 | LICENSE-MIT.txt |
| L0056 | MIT | autocfg 1.5.1 | LICENSE-MIT |
| L0057 | MIT | bit-set 0.10.0 | LICENSE-MIT |
| L0058 | MIT | bit-set 0.6.0, bit-vec 0.7.0, bit-vec 0.9.1 | LICENSE-MIT |
| L0059 | MIT | bitflags 1.3.2, bitflags 2.13.1, glob 0.3.4, log 0.4.35, num 0.4.3, num-bigint 0.4.8, num-complex 0.4.6, num-derive 0.4.2, num-integer 0.1.47, num-iter 0.1.4… | LICENSE-MIT |
| L0060 | MIT | block-buffer 0.10.4 | LICENSE-MIT |
| L0061 | MIT | block-buffer 0.12.2, block-padding 0.4.2, dbl 0.5.0 | LICENSE-MIT |
| L0062 | MIT | block2 0.5.1, objc2 0.5.2 | generated fallback (MIT) |
| L0063 | MIT | block2 0.6.2, objc-sys 0.3.5, objc2 0.6.5, objc2-encode 4.1.0 | generated fallback (MIT) |
| L0064 | MIT | bstr 1.14.0 | LICENSE-MIT |
| L0065 | MIT | bumpalo 3.20.3 | LICENSE-MIT |
| L0066 | MIT | bytemuck 1.25.2, bytemuck_derive 1.12.0 | LICENSE-MIT |
| L0067 | MIT | bytes 1.12.1 | LICENSE |
| L0068 | MIT | bzip2 0.5.2, bzip2 0.6.1, bzip2-sys 0.1.13+1.0.8 | LICENSE-MIT |
| L0069 | MIT | calloop 0.13.0, calloop 0.14.4, smithay-client-toolkit 0.19.2, smithay-client-toolkit 0.20.0 | LICENSE.txt |
| L0070 | MIT | calloop-wayland-source 0.3.0, calloop-wayland-source 0.4.1 | LICENSE.txt |
| L0071 | MIT | cbc 0.2.1, ctr 0.10.1 | LICENSE-MIT |
| L0072 | MIT | cc 1.4.3, cfg-if 1.0.4, filetime 0.2.29, filetime_creation 0.2.0, find-msvc-tools 0.1.11, jobserver 0.1.35, js-sys 0.3.104, pkg-config 0.3.34, scoped-tls 1.0… | LICENSE-MIT |
| L0073 | MIT | ccm 0.6.1, const-oid 0.10.3, cpufeatures 0.3.2 | LICENSE-MIT |
| L0074 | MIT | cesu8 1.1.0 | generated fallback (MIT) |
| L0075 | MIT | cexpr 0.6.0 | LICENSE-MIT |
| L0076 | MIT | cfg_aliases 0.2.2 | NOTICES.md |
| L0077 | MIT | cfg_aliases 0.2.2 | LICENSE |
| L0078 | MIT | cgl 0.3.2, core-foundation 0.10.1, core-foundation 0.9.4, core-foundation-sys 0.8.7, core-graphics 0.23.2, core-graphics-types 0.1.3, euclid 0.22.14 | LICENSE-MIT |
| L0079 | MIT | cipher 0.4.4 | LICENSE-MIT |
| L0080 | MIT | cipher 0.5.2 | LICENSE-MIT |
| L0081 | MIT | cmac 0.8.0, digest 0.10.7, hmac 0.12.1, hmac 0.13.0 | LICENSE-MIT |
| L0082 | MIT | cmov 0.5.4, hybrid-array 0.4.16 | LICENSE-MIT |
| L0083 | MIT | color_quant 1.1.0 | LICENSE |
| L0084 | MIT | combine 4.6.7 | LICENSE |
| L0085 | MIT | core_detect 1.0.0 | LICENSE-MIT |
| L0086 | MIT | coreaudio-rs 0.11.3, coreaudio-sys 0.2.18, either 1.19.0, itertools 0.13.0, itertools 0.15.0, petgraph 0.8.3 | LICENSE, LICENSE-MIT |
| L0087 | MIT | cpubits 0.1.1 | LICENSE-MIT |
| L0088 | MIT | cpufeatures 0.2.17 | LICENSE-MIT |
| L0089 | MIT | crc 3.4.0 | LICENSE-MIT |
| L0090 | MIT | crc-catalog 2.5.0 | generated fallback (MIT) |
| L0091 | MIT | crc32fast 1.5.0 | LICENSE-MIT |
| L0092 | MIT | crossbeam-channel 0.5.16, crossbeam-utils 0.8.22 | LICENSE-MIT |
| L0093 | MIT | crunchy 0.2.4 | LICENSE |
| L0094 | MIT | crypto-common 0.1.7 | LICENSE-MIT |
| L0095 | MIT | crypto-common 0.2.2 | LICENSE-MIT |
| L0096 | MIT | ctutils 0.4.9 | LICENSE-MIT |
| L0097 | MIT | cursor-icon 1.2.0, wayland-csd-frame 0.3.0 | LICENSE, LICENSE-MIT |
| L0098 | MIT | dasp_sample 0.11.0 | generated fallback (MIT) |
| L0099 | MIT | data-url 0.3.2, percent-encoding 2.3.2 | LICENSE-MIT |
| L0100 | MIT | deflate64 0.1.12 | LICENSE |
| L0101 | MIT | deranged 0.5.8 | LICENSE-MIT |
| L0102 | MIT | digest 0.11.3 | LICENSE-MIT |
| L0103 | MIT | dispatch 0.2.0 | generated fallback (MIT) |
| L0104 | MIT | dispatch2 0.3.1 | generated fallback (MIT) |
| L0105 | MIT | dlib 0.5.3 | LICENSE.txt |
| L0106 | MIT | document-features 0.2.12 | LICENSE-MIT |
| L0107 | MIT | downcast-rs 1.2.1 | LICENSE-MIT |
| L0108 | MIT | dpi 0.1.2 | LICENSE-LIBM-MIT |
| L0109 | MIT | ecolor 0.38.0 | generated fallback (MIT) |
| L0110 | MIT | eframe 0.38.0, egui 0.38.0, egui-winit 0.38.0, egui_glow 0.38.0, emath 0.38.0, epaint 0.38.0 | generated fallback (MIT) |
| L0111 | MIT | egui-wgpu 0.38.0 | generated fallback (MIT) |
| L0112 | MIT | encoding_rs 0.8.44, multiversion_no_op 1.0.0 | LICENSE-MIT |
| L0113 | MIT | enumflags2 0.7.12 | LICENSE-MIT |
| L0114 | MIT | enumflags2_derive 0.7.12 | LICENSE-MIT |
| L0115 | MIT | epaint_default_fonts 0.38.0 | Hack-Regular.txt |
| L0116 | MIT | epaint_default_fonts 0.38.0 | emoji-icon-font-mit-license.txt |
| L0117 | MIT | equivalent 1.0.2 | LICENSE-MIT |
| L0118 | MIT | errno 0.3.14 | LICENSE-MIT |
| L0119 | MIT | fallible-iterator 0.3.0 | LICENSE-MIT |
| L0120 | MIT | fallible-streaming-iterator 0.1.9 | LICENSE-MIT |
| L0121 | MIT | fax 0.2.7 | LICENSE |
| L0122 | MIT | fdeflate 0.3.7, image 0.25.10, image-webp 0.2.4 | LICENSE-MIT |
| L0123 | MIT | fearless_simd 1.3.0, kurbo 0.13.1, peniko 0.6.1, polycool 0.4.0 | LICENSE-MIT |
| L0124 | MIT | fearless_simd_macros 0.1.0 | LICENSE-MIT |
| L0125 | MIT | fixedbitset 0.5.9 | LICENSE-MIT |
| L0126 | MIT | flate2 1.1.9 | LICENSE-MIT |
| L0127 | MIT | float-cmp 0.9.0 | LICENSE |
| L0128 | MIT | font-types 0.12.7, read-fonts 0.46.0, skrifa 0.49.0 | LICENSE-MIT |
| L0129 | MIT | foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1 | LICENSE-MIT |
| L0130 | MIT | futures-core 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-task 0.3.34, futures-util 0.3.34 | LICENSE-MIT |
| L0131 | MIT | generic-array 0.14.7 | LICENSE |
| L0132 | MIT | getrandom 0.3.4 | LICENSE-MIT |
| L0133 | MIT | getrandom 0.4.3 | LICENSE-MIT |
| L0134 | MIT | gif 0.14.2 | LICENSE-MIT |
| L0135 | MIT | glifo 0.5.0 | LICENSE-MIT |
| L0136 | MIT | glutin-winit 0.5.0 | LICENSE |
| L0137 | MIT | guillotiere 0.7.0 | LICENSE-MIT |
| L0138 | MIT | harfrust 0.15.0 | LICENSE |
| L0139 | MIT | hashbrown 0.14.5, hashbrown 0.15.5, hashbrown 0.17.1 | LICENSE-MIT |
| L0140 | MIT | hashlink 0.9.1 | LICENSE-MIT |
| L0141 | MIT | hex 0.4.3 | LICENSE-MIT |
| L0142 | MIT | hkdf 0.13.0 | LICENSE-MIT |
| L0143 | MIT | imagesize 0.15.0 | LICENSE |
| L0144 | MIT | indexmap 2.14.0 | LICENSE-MIT |
| L0145 | MIT | inout 0.1.4 | LICENSE-MIT |
| L0146 | MIT | inout 0.2.6 | LICENSE-MIT |
| L0147 | MIT | jni 0.21.1 | LICENSE-MIT |
| L0148 | MIT | jni 0.22.4 | generated fallback (MIT) |
| L0149 | MIT | jni-macros 0.22.4 | generated fallback (MIT) |
| L0150 | MIT | jni-sys 0.3.1, jni-sys 0.4.1 | LICENSE-MIT |
| L0151 | MIT | jni-sys-macros 0.4.1 | generated fallback (MIT) |
| L0152 | MIT | libc 0.2.189 | LICENSE-MIT |
| L0153 | MIT | libredox 0.1.20 | LICENSE |
| L0154 | MIT | libsqlite3-sys 0.28.0, rusqlite 0.31.0 | LICENSE |
| L0155 | MIT | litrs 1.0.0 | LICENSE-MIT |
| L0156 | MIT | lock_api 0.4.14, parking_lot 0.12.5, parking_lot_core 0.9.12, rustc_version 0.4.1 | LICENSE-MIT |
| L0157 | MIT | lz4rip 0.12.20, lz4rip-core 0.7.2, lz4rip-decode 0.11.8, lz4rip-encode 0.10.27 | LICENSE |
| L0158 | MIT | lzma-rs 0.3.0 | LICENSE |
| L0159 | MIT | lzma-sys 0.1.20, xz2 0.1.7 | LICENSE-MIT |
| L0160 | MIT | mach2 0.4.3 | LICENSE-MIT |
| L0161 | MIT | md-5 0.11.0, sha1 0.11.0, sha2 0.11.3 | LICENSE-MIT |
| L0162 | MIT | md4 0.11.0 | LICENSE-MIT |
| L0163 | MIT | memmap2 0.9.11 | LICENSE-MIT |
| L0164 | MIT | memoffset 0.9.1 | LICENSE |
| L0165 | MIT | miniz_oxide 0.8.9 | LICENSE |
| L0166 | MIT | miniz_oxide 0.8.9 | LICENSE-MIT.md |
| L0167 | MIT | mio 1.2.4 | LICENSE |
| L0168 | MIT | naga 30.0.2, naga-types 30.0.2, wgpu 30.0.2, wgpu-core 30.0.2, wgpu-core-deps-windows-linux-android 30.0.2, wgpu-hal 30.0.2, wgpu-naga-bridge 30.0.2, wgpu-ty… | LICENSE.MIT |
| L0169 | MIT | ndk 0.8.0, ndk 0.9.0 | generated fallback (MIT) |
| L0170 | MIT | ndk-context 0.1.1, ndk-sys 0.5.0+25.2.9519653, ndk-sys 0.6.0+11769913 | generated fallback (MIT) |
| L0171 | MIT | nohash-hasher 0.2.0 | LICENSE-MIT |
| L0172 | MIT | nom 7.1.3, nom 8.0.0 | LICENSE |
| L0173 | MIT | normpath 1.5.2 | LICENSE-MIT |
| L0174 | MIT | nt-time 0.8.1 | generated fallback (MIT) |
| L0175 | MIT | num-conv 0.2.2 | LICENSE-MIT |
| L0176 | MIT | objc2-app-kit 0.2.2, objc2-app-kit 0.3.2 | generated fallback (MIT) |
| L0177 | MIT | objc2-cloud-kit 0.2.2 | generated fallback (MIT) |
| L0178 | MIT | objc2-contacts 0.2.2 | generated fallback (MIT) |
| L0179 | MIT | objc2-core-data 0.2.2 | generated fallback (MIT) |
| L0180 | MIT | objc2-core-foundation 0.3.2 | generated fallback (MIT) |
| L0181 | MIT | objc2-core-graphics 0.3.2 | generated fallback (MIT) |
| L0182 | MIT | objc2-core-image 0.2.2 | generated fallback (MIT) |
| L0183 | MIT | objc2-core-location 0.2.2 | generated fallback (MIT) |
| L0184 | MIT | objc2-foundation 0.2.2, objc2-foundation 0.3.2 | generated fallback (MIT) |
| L0185 | MIT | objc2-io-surface 0.3.2 | generated fallback (MIT) |
| L0186 | MIT | objc2-link-presentation 0.2.2 | generated fallback (MIT) |
| L0187 | MIT | objc2-metal 0.2.2 | generated fallback (MIT) |
| L0188 | MIT | objc2-quartz-core 0.2.2 | generated fallback (MIT) |
| L0189 | MIT | objc2-symbols 0.2.2 | generated fallback (MIT) |
| L0190 | MIT | objc2-ui-kit 0.2.2, objc2-ui-kit 0.3.2 | generated fallback (MIT) |
| L0191 | MIT | objc2-uniform-type-identifiers 0.2.2 | generated fallback (MIT) |
| L0192 | MIT | objc2-user-notifications 0.2.2 | generated fallback (MIT) |
| L0193 | MIT | opener 0.8.5 | LICENSE-THIRD-PARTY |
| L0194 | MIT | orbclient 0.3.55 | LICENSE |
| L0195 | MIT | os_pipe 1.2.4 | LICENSE |
| L0196 | MIT | pbkdf2 0.12.2, pbkdf2 0.13.0 | LICENSE-MIT |
| L0197 | MIT | phf 0.14.0, phf_generator 0.14.0, phf_macros 0.14.0, phf_shared 0.14.0 | LICENSE |
| L0198 | MIT | pico-args 0.5.0 | LICENSE |
| L0199 | MIT | plain 0.2.3 | LICENSE-MIT |
| L0200 | MIT | png 0.18.1 | LICENSE-MIT |
| L0201 | MIT | powerfmt 0.2.0 | LICENSE-MIT |
| L0202 | MIT | profiling 1.0.18 | generated fallback (MIT) |
| L0203 | MIT | quick-error 2.0.1 | LICENSE-MIT |
| L0204 | MIT | quick-xml 0.41.0 | LICENSE-MIT.md |
| L0205 | MIT | r-efi 5.3.0, r-efi 6.0.0 | generated fallback (MIT) |
| L0206 | MIT | rand_core 0.10.1 | LICENSE-MIT |
| L0207 | MIT | raw-window-handle 0.6.2 | LICENSE-MIT.md |
| L0208 | MIT | redox_syscall 0.4.1, redox_syscall 0.5.18, redox_syscall 0.9.2 | LICENSE |
| L0209 | MIT | renderdoc-sys 1.1.0 | LICENSE-MIT |
| L0210 | MIT | resvg 0.50.0, usvg 0.50.0 | LICENSE-MIT |
| L0211 | MIT | rgb 0.8.53 | LICENSE |
| L0212 | MIT | roxmltree 0.21.3 | LICENSE-MIT |
| L0213 | MIT | same-file 1.0.6, winapi-util 0.1.11 | LICENSE-MIT |
| L0214 | MIT | scopeguard 1.2.0 | LICENSE-MIT |
| L0215 | MIT | secret-service 5.2.0 | LICENSE-MIT |
| L0216 | MIT | security-framework 3.7.0, security-framework-sys 2.17.0 | LICENSE-MIT |
| L0217 | MIT | serde_spanned 1.1.3, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.13+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, toml_writer 1.2.0+spe… | LICENSE-MIT |
| L0218 | MIT | sha1 0.10.7, sha2 0.10.9 | LICENSE-MIT |
| L0219 | MIT | shlex 1.3.0, shlex 2.0.1 | LICENSE-MIT |
| L0220 | MIT | signal-hook-registry 1.4.8 | LICENSE-MIT |
| L0221 | MIT | simd-adler32 0.3.10 | LICENSE.md |
| L0222 | MIT | simplecss 0.2.2 | LICENSE-MIT |
| L0223 | MIT | siphasher 1.0.3 | generated fallback (MIT) |
| L0224 | MIT | slab 0.4.12 | LICENSE |
| L0225 | MIT | smallvec 1.16.6 | LICENSE-MIT |
| L0226 | MIT | smb2 0.44.0 | LICENSE-MIT |
| L0227 | MIT | smithay-clipboard 0.7.3 | LICENSE |
| L0228 | MIT | stable_deref_trait 1.2.1 | LICENSE-MIT |
| L0229 | MIT | static_assertions 1.1.0 | LICENSE-MIT |
| L0230 | MIT | strict-num 0.1.1 | LICENSE |
| L0231 | MIT | svgtypes 0.16.2, ttf-parser 0.25.1 | LICENSE-MIT |
| L0232 | MIT | synstructure 0.13.2 | LICENSE |
| L0233 | MIT | tar 0.4.47 | LICENSE-MIT |
| L0234 | MIT | tempfile 3.27.0 | LICENSE-MIT |
| L0235 | MIT | tiff 0.11.3 | LICENSE |
| L0236 | MIT | time 0.3.55, time-core 0.1.9, time-macros 0.2.32 | LICENSE-MIT |
| L0237 | MIT | tokio 1.54.2 | LICENSE |
| L0238 | MIT | tracing 0.1.44, tracing-attributes 0.1.31, tracing-core 0.1.36 | LICENSE |
| L0239 | MIT | trash 5.4.2 | LICENSE.txt |
| L0240 | MIT | tree_magic_mini 3.2.2 | LICENSE |
| L0241 | MIT | type-map 0.5.1 | LICENSE-MIT |
| L0242 | MIT | typenum 1.20.1 | LICENSE-MIT |
| L0243 | MIT | uds_windows 1.2.1 | LICENSE |
| L0244 | MIT | unicode-properties 0.1.5, unicode-segmentation 1.13.3, unicode-width 0.1.14 | LICENSE-MIT |
| L0245 | MIT | universal-hash 0.6.1 | LICENSE-MIT |
| L0246 | MIT | urlencoding 2.1.3 | LICENSE |
| L0247 | MIT | uuid 1.29.3 | LICENSE-MIT |
| L0248 | MIT | vcpkg 0.2.15 | LICENSE-MIT |
| L0249 | MIT | vello_common 0.4.0, vello_cpu 0.4.0 | LICENSE-MIT |
| L0250 | MIT | version_check 0.9.5 | LICENSE-MIT |
| L0251 | MIT | wayland-backend 0.3.17, wayland-client 0.31.15, wayland-cursor 0.31.14, wayland-protocols 0.32.13, wayland-protocols-experimental 20250721.0.1, wayland-proto… | LICENSE.txt |
| L0252 | MIT | wayland-protocols 0.32.13 | COPYING |
| L0253 | MIT | web-time 1.1.0 | LICENSE-MIT |
| L0254 | MIT | weezl 0.1.12 | LICENSE-MIT |
| L0255 | MIT | windows 0.54.0, windows 0.62.2, windows-collections 0.3.2, windows-core 0.54.0, windows-core 0.62.2, windows-future 0.3.2, windows-implement 0.60.2, windows-… | license-mit |
| L0256 | MIT | winnow 1.0.4 | LICENSE-MIT |
| L0257 | MIT | winresource 0.1.34 | LICENSE |
| L0258 | MIT | wl-clipboard-rs 0.9.5 | LICENSE-MIT |
| L0259 | MIT | x11rb 0.13.2, x11rb-protocol 0.13.2 | LICENSE-MIT |
| L0260 | MIT | xcursor 0.3.11 | LICENSE |
| L0261 | MIT | xkbcommon-dl 0.4.2 | LICENSE |
| L0262 | MIT | xkeysym 0.2.1 | LICENSE-MIT |
| L0263 | MIT | xml-rs 0.8.29 | LICENSE |
| L0264 | MIT | zbus 5.19.0, zbus_macros 5.19.0, zbus_names 4.3.5, zbus_xml 5.2.1, zvariant 5.15.1, zvariant_derive 5.15.1 | LICENSE |
| L0265 | MIT | zcheapstr 1.4.0 | LICENSE |
| L0266 | MIT | zerocopy 0.8.56, zerocopy-derive 0.8.56 | LICENSE-MIT |
| L0267 | MIT | zeroize 1.9.0 | LICENSE-MIT |
| L0268 | MIT | zip 2.4.2 | LICENSE |
| L0269 | MIT | zstd 0.13.3, zstd-safe 7.2.4, zstd-sys 2.0.16+zstd.1.5.7 | LICENSE, LICENSE.Mit |
| L0270 | MIT | zune-core 0.5.3, zune-jpeg 0.5.15 | LICENSE-MIT |
| L0271 | OFL-1.1 | epaint_default_fonts 0.38.0 | OFL.txt |
| L0272 | Ubuntu-font-1.0 | epaint_default_fonts 0.38.0 | UFL.txt |
| L0273 | Unicode-3.0 | unicode-ident 1.0.24 | LICENSE-UNICODE |
| L0274 | Unicode-3.0 | unicode-properties 0.1.5 | LICENSE-UNICODE |
| L0275 | Unicode-3.0 | yoke 0.8.3, yoke-derive 0.8.2, zerofrom 0.1.8, zerofrom-derive 0.1.7 | LICENSE |
| L0276 | Zlib | foldhash 0.1.5, foldhash 0.2.0 | LICENSE |
| L0277 | Zlib | slotmap 1.1.1 | LICENSE |

---

Generated by `scripts/generate_third_party_notices.py` from `Cargo.lock`. Re-run after updating dependencies.
