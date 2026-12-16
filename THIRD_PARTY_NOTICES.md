# Third-Party Notices

PikoViewer (微图) is licensed under the **Apache License 2.0**. This file lists third-party Rust crates used by PikoViewer and the license texts that apply to them.

The inventory is generated from `Cargo.lock` (including build, development and cross-platform dependencies). For crates that offer a choice of licenses (`OR`), PikoViewer uses the permissive option(s) listed under **Selected licenses** below; GPL/LGPL alternatives are not elected. All full license and notice texts are bundled in [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt).

- Third-party packages: **557**
- Unique license/notice texts: **275**
- Packages with generated canonical fallback text: **67** (published crates that omit license files)

Selected license summary:

| Selected license | Packages |
|---|---:|
| MIT | 514 |
| Apache-2.0 | 27 |
| Unicode-3.0 | 6 |
| BSD-3-Clause | 5 |
| BSD-2-Clause | 3 |
| Zlib | 3 |
| BSL-1.0 | 2 |
| ISC | 1 |
| OFL-1.1 | 1 |
| Ubuntu-font-1.0 | 1 |

## Direct dependencies

| Crate | Version | Purpose | Declared license | Selected license(s) | License texts |
|---|---|---|---|---|---|
| [ab_glyph](https://github.com/alexheretic/ab-glyph) | 0.2.32 | Font loading and glyph rasterization | `Apache-2.0` | Apache-2.0 | L0001 |
| [arboard](https://github.com/1Password/arboard) | 3.7.0 | Clipboard image/text integration | `MIT OR Apache-2.0` | MIT | L0050 |
| [cpal](https://github.com/rustaudio/cpal) | 0.15.3 | Cross-platform audio output | `Apache-2.0` | Apache-2.0 | L0003 |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.16 | Worker/channel communication | `MIT OR Apache-2.0` | MIT | L0091, L0016 |
| [dunce](https://gitlab.com/kornelski/dunce) | 1.0.5 | Windows path canonicalization | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0006 |
| [eframe](https://github.com/emilk/egui/tree/main/crates/eframe) | 0.38.0 | Application window and eframe runtime | `MIT OR Apache-2.0` | MIT | L0109 |
| [egui](https://github.com/emilk/egui) | 0.38.0 | Immediate-mode GUI framework | `MIT OR Apache-2.0` | MIT | L0109 |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | 0.8.44 | Legacy ZIP filename decoding (GBK/CP949 etc.) | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | MIT, BSD-3-Clause | L0111, L0025 |
| [image](https://github.com/image-rs/image) | 0.25.10 | Image decoding and encoding | `MIT OR Apache-2.0` | MIT | L0121 |
| [kamadak-exif](https://github.com/kamadak/exif-rs) | 0.6.2 | EXIF metadata parsing | `BSD-2-Clause` | BSD-2-Clause | L0022 |
| [keyring](https://github.com/open-source-cooperative/keyring-rs) | 4.2.0 | Direct dependency | `MIT OR Apache-2.0` | MIT | L0048 |
| [opener](https://github.com/Seeker14491/opener) | 0.8.5 | Open files/URLs with default applications | `MIT OR Apache-2.0` | MIT | L0046, L0192 |
| [resvg](https://github.com/linebender/resvg) | 0.50.0 | SVG rendering and icon rasterization | `Apache-2.0 OR MIT` | MIT | L0209 |
| [rusqlite](https://github.com/rusqlite/rusqlite) | 0.31.0 | SQLite thumbnail cache | `MIT` | MIT | L0153 |
| [serde](https://github.com/serde-rs/serde) | 1.0.229 | Settings/JSON serialization | `MIT OR Apache-2.0` | MIT | L0037 |
| [serde_json](https://github.com/serde-rs/json) | 1.0.157 | Settings and ffprobe JSON parsing | `MIT OR Apache-2.0` | MIT | L0037 |
| [sevenz-rust](https://github.com/dyz1990/sevenz-rust) | 0.6.1 | 7z archive reading | `Apache-2.0` | Apache-2.0 | L0003 |
| [sha2](https://github.com/RustCrypto/hashes) | 0.10.9 | Path/cache hashing | `MIT OR Apache-2.0` | MIT | L0217 |
| [smb2](https://github.com/vdavid/smb2) | 0.44.0 | Pure-Rust SMB2/3 client | `MIT OR Apache-2.0` | MIT | L0225 |
| [tempfile](https://github.com/Stebalien/tempfile) | 3.27.0 | Temporary files in tests (dev dependency) | `MIT OR Apache-2.0` | MIT | L0232 |
| [tokio](https://github.com/tokio-rs/tokio) | 1.54.2 | Async runtime for SMB I/O | `MIT` | MIT | L0235 |
| [trash](https://github.com/Byron/trash-rs) | 5.4.2 | Move files to the system trash | `MIT` | MIT | L0237 |
| [walkdir](https://github.com/BurntSushi/walkdir) | 2.5.0 | Recursive directory search | `Unlicense/MIT` | MIT | L0031, L0043 |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.59.0 | Windows platform APIs | `MIT OR Apache-2.0` | MIT | L0253 |
| [winresource](https://github.com/BenjaminRi/winresource) | 0.1.34 | Windows executable icon embedding (build script) | `MIT` | MIT | L0255 |
| [zip](https://github.com/zip-rs/zip2.git) | 2.4.2 | ZIP archive reading | `MIT` | MIT | L0266 |

## Runtime / bundled external components

- **FFmpeg / ffprobe** are optional external executables invoked at runtime for video/audio decoding; they are not bundled or linked into PikoViewer. Users install FFmpeg separately under its own license (LGPL/GPL depending on the build).
- **SQLite** is embedded through `rusqlite` / `libsqlite3-sys` (`bundled` feature). SQLite is in the public domain; the Rust bindings are MIT licensed (see inventory).
- **Bundled fonts in `epaint_default_fonts`** (Hack, Ubuntu Light, and optional icon/emoji fonts) retain their OFL-1.1 / Ubuntu Font Licence texts, included below and in `THIRD_PARTY_LICENSES.txt`.

## All third-party packages

| Package | Version | Declared license | Selected license(s) | License texts |
|---|---|---|---|---|
| ab_glyph | 0.2.32 | `Apache-2.0` | Apache-2.0 | L0001 |
| ab_glyph_rasterizer | 0.1.10 | `Apache-2.0` | Apache-2.0 | L0001 |
| accesskit | 0.25.2 | `MIT OR Apache-2.0` | MIT | L0036 |
| accesskit_atspi_common | 0.21.2 | `MIT OR Apache-2.0` | MIT | L0036 |
| accesskit_consumer | 0.39.3 | `MIT OR Apache-2.0` | MIT | L0036 |
| accesskit_ios | 0.3.0 | `MIT OR Apache-2.0` | MIT | L0036 |
| accesskit_macos | 0.27.3 | `MIT OR Apache-2.0` | MIT | L0036 |
| accesskit_unix | 0.24.2 | `MIT OR Apache-2.0` | MIT | L0036 |
| accesskit_windows | 0.35.3 | `MIT OR Apache-2.0` | MIT | L0036 |
| accesskit_winit | 0.34.3 | `Apache-2.0` | Apache-2.0 | L0002 |
| adler2 | 2.0.1 | `0BSD OR MIT OR Apache-2.0` | MIT | L0037 |
| aead | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0038 |
| aes | 0.8.4 | `MIT OR Apache-2.0` | MIT | L0039 |
| aes | 0.9.4 | `MIT OR Apache-2.0` | MIT | L0040 |
| aes-gcm | 0.11.1 | `Apache-2.0 OR MIT` | MIT | L0041 |
| ahash | 0.8.12 | `MIT OR Apache-2.0` | MIT | L0042 |
| aho-corasick | 1.1.5 | `Unlicense OR MIT` | MIT | L0031, L0043 |
| alsa | 0.9.1 | `Apache-2.0/MIT` | MIT | L0044 |
| alsa-sys | 0.3.1 | `MIT` | MIT | L0045 |
| android-activity | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0046 |
| android-properties | 0.2.2 | `MIT` | MIT | L0047 |
| apple-native-keyring-store | 1.0.3 | `MIT OR Apache-2.0` | MIT | L0048 |
| arbitrary | 1.4.2 | `MIT OR Apache-2.0` | MIT | L0049 |
| arboard | 3.7.0 | `MIT OR Apache-2.0` | MIT | L0050 |
| arrayref | 0.3.9 | `BSD-2-Clause` | BSD-2-Clause | L0021 |
| arrayvec | 0.7.8 | `MIT OR Apache-2.0` | MIT | L0051 |
| as-raw-xcb-connection | 1.0.1 | `MIT OR Apache-2.0` | MIT | L0052 |
| async-broadcast | 0.7.2 | `MIT OR Apache-2.0` | MIT | L0053 |
| async-channel | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| async-executor | 1.14.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| async-io | 2.6.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| async-lock | 3.4.2 | `Apache-2.0 OR MIT` | MIT | L0037 |
| async-process | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| async-recursion | 1.1.1 | `MIT OR Apache-2.0` | MIT | L0037 |
| async-signal | 0.2.14 | `Apache-2.0 OR MIT` | MIT | L0037 |
| async-task | 4.7.1 | `Apache-2.0 OR MIT` | MIT | L0037 |
| async-trait | 0.1.92 | `MIT OR Apache-2.0` | MIT | L0037 |
| atomic-waker | 1.1.2 | `Apache-2.0 OR MIT` | MIT | L0037, L0017 |
| atspi | 0.29.0 | `Apache-2.0 OR MIT` | MIT | L0054 |
| atspi-common | 0.13.0 | `Apache-2.0 OR MIT` | MIT | L0054 |
| atspi-proxies | 0.13.0 | `Apache-2.0 OR MIT` | MIT | L0054 |
| autocfg | 1.5.1 | `Apache-2.0 OR MIT` | MIT | L0055 |
| bindgen | 0.72.1 | `BSD-3-Clause` | BSD-3-Clause | L0024 |
| bit-set | 0.10.0 | `Apache-2.0 OR MIT` | MIT | L0056 |
| bit-set | 0.6.0 | `MIT/Apache-2.0` | MIT | L0057 |
| bit-vec | 0.7.0 | `MIT/Apache-2.0` | MIT | L0057 |
| bit-vec | 0.9.1 | `Apache-2.0 OR MIT` | MIT | L0057 |
| bitflags | 1.3.2 | `MIT/Apache-2.0` | MIT | L0058 |
| bitflags | 2.13.1 | `MIT OR Apache-2.0` | MIT | L0058 |
| block-buffer | 0.10.4 | `MIT OR Apache-2.0` | MIT | L0059 |
| block-buffer | 0.12.2 | `MIT OR Apache-2.0` | MIT | L0060 |
| block-padding | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0060 |
| block2 | 0.5.1 | `MIT` | MIT | L0061 |
| block2 | 0.6.2 | `MIT` | MIT | L0062 |
| blocking | 1.6.2 | `Apache-2.0 OR MIT` | MIT | L0037 |
| bstr | 1.14.0 | `MIT OR Apache-2.0` | MIT | L0063 |
| bumpalo | 3.20.3 | `MIT OR Apache-2.0` | MIT | L0064 |
| bytemuck | 1.25.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0065 |
| bytemuck_derive | 1.12.0 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0065 |
| byteorder | 1.5.0 | `Unlicense OR MIT` | MIT | L0031, L0043 |
| byteorder-lite | 0.1.0 | `Unlicense OR MIT` | MIT | L0043 |
| bytes | 1.12.1 | `MIT` | MIT | L0066 |
| bzip2 | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0067 |
| bzip2-sys | 0.1.13+1.0.8 | `MIT/Apache-2.0` | MIT | L0067 |
| calloop | 0.13.0 | `MIT` | MIT | L0068 |
| calloop | 0.14.4 | `MIT` | MIT | L0068 |
| calloop-wayland-source | 0.3.0 | `MIT` | MIT | L0069 |
| calloop-wayland-source | 0.4.1 | `MIT` | MIT | L0069 |
| cbc | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0070 |
| cc | 1.4.3 | `MIT OR Apache-2.0` | MIT | L0071 |
| ccm | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0072 |
| cesu8 | 1.1.0 | `Apache-2.0/MIT` | MIT | L0073 |
| cexpr | 0.6.0 | `Apache-2.0/MIT` | MIT | L0074 |
| cfg-if | 1.0.4 | `MIT OR Apache-2.0` | MIT | L0071 |
| cfg_aliases | 0.2.2 | `MIT` | MIT | L0076, L0075 |
| cgl | 0.3.2 | `MIT / Apache-2.0` | MIT | L0077 |
| chrono | 0.4.45 | `MIT OR Apache-2.0` | MIT | L0018 |
| cipher | 0.4.4 | `MIT OR Apache-2.0` | MIT | L0078 |
| cipher | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0079 |
| clang-sys | 1.9.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| clipboard-win | 5.4.1 | `BSL-1.0` | BSL-1.0 | L0028 |
| cmac | 0.8.0 | `MIT OR Apache-2.0` | MIT | L0080 |
| cmov | 0.5.4 | `Apache-2.0 OR MIT` | MIT | L0081 |
| codespan-reporting | 0.13.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| color | 0.3.3 | `Apache-2.0 OR MIT` | MIT | L0046 |
| color_quant | 1.1.0 | `MIT` | MIT | L0082 |
| combine | 4.6.7 | `MIT` | MIT | L0083 |
| concurrent-queue | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| const-oid | 0.10.3 | `Apache-2.0 OR MIT` | MIT | L0072 |
| constant_time_eq | 0.3.1 | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0004 |
| core-foundation | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0077 |
| core-foundation | 0.9.4 | `MIT OR Apache-2.0` | MIT | L0077 |
| core-foundation-sys | 0.8.7 | `MIT OR Apache-2.0` | MIT | L0077 |
| core-graphics | 0.23.2 | `MIT OR Apache-2.0` | MIT | L0077 |
| core-graphics-types | 0.1.3 | `MIT OR Apache-2.0` | MIT | L0077 |
| core_detect | 1.0.0 | `MIT/Apache-2.0` | MIT | L0084 |
| coreaudio-rs | 0.11.3 | `MIT/Apache-2.0` | MIT | L0085 |
| coreaudio-sys | 0.2.18 | `MIT` | MIT | L0085 |
| cpal | 0.15.3 | `Apache-2.0` | Apache-2.0 | L0003 |
| cpubits | 0.1.1 | `MIT OR Apache-2.0` | MIT | L0086 |
| cpufeatures | 0.2.17 | `MIT OR Apache-2.0` | MIT | L0087 |
| cpufeatures | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0072 |
| crc | 3.4.0 | `MIT OR Apache-2.0` | MIT | L0088 |
| crc-catalog | 2.5.0 | `MIT OR Apache-2.0` | MIT | L0089 |
| crc32fast | 1.5.0 | `MIT OR Apache-2.0` | MIT | L0090 |
| crossbeam-channel | 0.5.16 | `MIT OR Apache-2.0` | MIT | L0091, L0016 |
| crossbeam-utils | 0.8.22 | `MIT OR Apache-2.0` | MIT | L0091 |
| crunchy | 0.2.4 | `MIT` | MIT | L0092 |
| crypto-common | 0.1.7 | `MIT OR Apache-2.0` | MIT | L0093 |
| crypto-common | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0094 |
| ctr | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0070 |
| ctutils | 0.4.9 | `Apache-2.0 OR MIT` | MIT | L0095 |
| cursor-icon | 1.2.0 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0096 |
| dasp_sample | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0097 |
| data-url | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0098 |
| dbl | 0.5.0 | `MIT OR Apache-2.0` | MIT | L0060 |
| deflate64 | 0.1.12 | `MIT` | MIT | L0099 |
| deranged | 0.5.8 | `MIT OR Apache-2.0` | MIT | L0100 |
| derive_arbitrary | 1.4.2 | `MIT OR Apache-2.0` | MIT | L0049 |
| digest | 0.10.7 | `MIT OR Apache-2.0` | MIT | L0080 |
| digest | 0.11.3 | `MIT OR Apache-2.0` | MIT | L0101 |
| dispatch | 0.2.0 | `MIT` | MIT | L0102 |
| dispatch2 | 0.3.1 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0103 |
| displaydoc | 0.2.7 | `MIT OR Apache-2.0` | MIT | L0037 |
| dlib | 0.5.3 | `MIT` | MIT | L0104 |
| document-features | 0.2.12 | `MIT OR Apache-2.0` | MIT | L0105 |
| downcast-rs | 1.2.1 | `MIT/Apache-2.0` | MIT | L0106 |
| dpi | 0.1.2 | `Apache-2.0 AND MIT` | MIT, Apache-2.0 | L0005, L0107 |
| dunce | 1.0.5 | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0006 |
| ecolor | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0108 |
| eframe | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0109 |
| egui | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0109 |
| egui-wgpu | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0110 |
| egui-winit | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0109 |
| egui_glow | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0109 |
| either | 1.19.0 | `MIT OR Apache-2.0` | MIT | L0085 |
| emath | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0109 |
| encoding_rs | 0.8.44 | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | MIT, BSD-3-Clause | L0111, L0025 |
| endi | 1.1.1 | `MIT` | MIT | L0037 |
| enumflags2 | 0.7.12 | `MIT OR Apache-2.0` | MIT | L0112 |
| enumflags2_derive | 0.7.12 | `MIT OR Apache-2.0` | MIT | L0113 |
| epaint | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0109 |
| epaint_default_fonts | 0.38.0 | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | MIT, OFL-1.1, Ubuntu-font-1.0 | L0032, L0115, L0114, L0269, L0270 |
| equivalent | 1.0.2 | `Apache-2.0 OR MIT` | MIT | L0116 |
| errno | 0.3.14 | `MIT OR Apache-2.0` | MIT | L0117 |
| error-code | 3.4.0 | `BSL-1.0` | BSL-1.0 | L0029 |
| euclid | 0.22.14 | `MIT OR Apache-2.0` | MIT | L0077 |
| event-listener | 5.4.2 | `Apache-2.0 OR MIT` | MIT | L0037 |
| event-listener-strategy | 0.5.4 | `Apache-2.0 OR MIT` | MIT | L0037 |
| fallible-iterator | 0.3.0 | `MIT/Apache-2.0` | MIT | L0118 |
| fallible-streaming-iterator | 0.1.9 | `MIT/Apache-2.0` | MIT | L0119 |
| fastrand | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| fax | 0.2.7 | `MIT` | MIT | L0120 |
| fdeflate | 0.3.7 | `MIT OR Apache-2.0` | MIT | L0121 |
| fearless_simd | 1.3.0 | `Apache-2.0 OR MIT` | MIT | L0122 |
| fearless_simd_macros | 0.1.0 | `Apache-2.0 OR MIT` | MIT | L0123 |
| filetime | 0.2.29 | `MIT/Apache-2.0` | MIT | L0071 |
| filetime_creation | 0.2.0 | `MIT/Apache-2.0` | MIT | L0071 |
| find-msvc-tools | 0.1.11 | `MIT OR Apache-2.0` | MIT | L0071 |
| fixedbitset | 0.5.9 | `MIT OR Apache-2.0` | MIT | L0124 |
| flate2 | 1.1.9 | `MIT OR Apache-2.0` | MIT | L0125 |
| float-cmp | 0.9.0 | `MIT` | MIT | L0126 |
| foldhash | 0.1.5 | `Zlib` | Zlib | L0274 |
| foldhash | 0.2.0 | `Zlib` | Zlib | L0274 |
| font-types | 0.12.7 | `MIT OR Apache-2.0` | MIT | L0127 |
| foreign-types | 0.5.0 | `MIT/Apache-2.0` | MIT | L0128 |
| foreign-types-macros | 0.2.4 | `MIT/Apache-2.0` | MIT | L0128 |
| foreign-types-shared | 0.3.1 | `MIT/Apache-2.0` | MIT | L0128 |
| futures-core | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0129 |
| futures-io | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0129 |
| futures-lite | 2.6.1 | `Apache-2.0 OR MIT` | MIT | L0037, L0017 |
| futures-macro | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0129 |
| futures-task | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0129 |
| futures-util | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0129 |
| generic-array | 0.14.7 | `MIT` | MIT | L0130 |
| gethostname | 1.1.0 | `Apache-2.0` | Apache-2.0 | L0007 |
| getrandom | 0.3.4 | `MIT OR Apache-2.0` | MIT | L0131 |
| getrandom | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0132 |
| ghash | 0.6.0 | `Apache-2.0 OR MIT` | MIT | L0041 |
| gif | 0.14.2 | `MIT OR Apache-2.0` | MIT | L0133 |
| gl_generator | 0.14.0 | `Apache-2.0` | Apache-2.0 | L0008 |
| glifo | 0.5.0 | `Apache-2.0 OR MIT` | MIT | L0134 |
| glob | 0.3.4 | `MIT OR Apache-2.0` | MIT | L0058 |
| glow | 0.17.0 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0037 |
| glutin | 0.32.3 | `Apache-2.0` | Apache-2.0 | L0009 |
| glutin-winit | 0.5.0 | `MIT` | MIT | L0135 |
| glutin_egl_sys | 0.7.1 | `Apache-2.0` | Apache-2.0 | L0009 |
| glutin_glx_sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0009 |
| glutin_wgl_sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0009 |
| guillotiere | 0.7.0 | `MIT/Apache-2.0` | MIT | L0136 |
| half | 2.7.1 | `MIT OR Apache-2.0` | MIT | L0046 |
| harfrust | 0.15.0 | `MIT` | MIT | L0137 |
| hashbrown | 0.14.5 | `MIT OR Apache-2.0` | MIT | L0138 |
| hashbrown | 0.15.5 | `MIT OR Apache-2.0` | MIT | L0138 |
| hashbrown | 0.17.1 | `MIT OR Apache-2.0` | MIT | L0138 |
| hashlink | 0.9.1 | `MIT OR Apache-2.0` | MIT | L0139 |
| hermit-abi | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0037 |
| hex | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0140 |
| hkdf | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0141 |
| hmac | 0.12.1 | `MIT OR Apache-2.0` | MIT | L0080 |
| hmac | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0080 |
| hybrid-array | 0.4.16 | `MIT OR Apache-2.0` | MIT | L0081 |
| image | 0.25.10 | `MIT OR Apache-2.0` | MIT | L0121 |
| image-webp | 0.2.4 | `MIT OR Apache-2.0` | MIT | L0121 |
| imagesize | 0.15.0 | `MIT` | MIT | L0142 |
| indexmap | 2.14.0 | `Apache-2.0 OR MIT` | MIT | L0143 |
| inout | 0.1.4 | `MIT OR Apache-2.0` | MIT | L0144 |
| inout | 0.2.6 | `MIT OR Apache-2.0` | MIT | L0145 |
| itertools | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0085 |
| itertools | 0.15.0 | `MIT OR Apache-2.0` | MIT | L0085 |
| itoa | 1.0.19 | `MIT OR Apache-2.0` | MIT | L0037 |
| jiff | 1.1.1 | `Unlicense OR MIT` | MIT | L0031, L0043 |
| jiff-core | 1.1.1 | `Unlicense OR MIT` | MIT | L0031, L0043 |
| jiff-static | 1.1.1 | `Unlicense OR MIT` | MIT | L0031, L0043 |
| jni | 0.21.1 | `MIT/Apache-2.0` | MIT | L0146 |
| jni | 0.22.4 | `MIT OR Apache-2.0` | MIT | L0147 |
| jni-macros | 0.22.4 | `MIT OR Apache-2.0` | MIT | L0148 |
| jni-sys | 0.3.1 | `MIT OR Apache-2.0` | MIT | L0149 |
| jni-sys | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0149 |
| jni-sys-macros | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0150 |
| jobserver | 0.1.35 | `MIT OR Apache-2.0` | MIT | L0071 |
| js-sys | 0.3.104 | `MIT OR Apache-2.0` | MIT | L0071 |
| kamadak-exif | 0.6.2 | `BSD-2-Clause` | BSD-2-Clause | L0022 |
| keyring | 4.2.0 | `MIT OR Apache-2.0` | MIT | L0048 |
| keyring-core | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0048 |
| khronos_api | 3.1.0 | `Apache-2.0` | Apache-2.0 | L0010 |
| kurbo | 0.13.1 | `Apache-2.0 OR MIT` | MIT | L0122 |
| libc | 0.2.189 | `MIT OR Apache-2.0` | MIT | L0151 |
| libloading | 0.8.9 | `ISC` | ISC | L0030 |
| libm | 0.2.16 | `MIT` | MIT | L0019 |
| libredox | 0.1.20 | `MIT` | MIT | L0152 |
| libsqlite3-sys | 0.28.0 | `MIT` | MIT | L0153 |
| linebender_resource_handle | 0.1.1 | `Apache-2.0 OR MIT` | MIT | L0046 |
| linux-raw-sys | 0.12.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0037 |
| linux-raw-sys | 0.4.15 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0037 |
| litrs | 1.0.0 | `MIT OR Apache-2.0` | MIT | L0154 |
| lock_api | 0.4.14 | `MIT OR Apache-2.0` | MIT | L0155 |
| log | 0.4.35 | `MIT OR Apache-2.0` | MIT | L0058 |
| lz4rip | 0.12.20 | `MIT` | MIT | L0156 |
| lz4rip-core | 0.7.2 | `MIT` | MIT | L0156 |
| lz4rip-decode | 0.11.8 | `MIT` | MIT | L0156 |
| lz4rip-encode | 0.10.27 | `MIT` | MIT | L0156 |
| lzma-rs | 0.3.0 | `MIT` | MIT | L0157 |
| lzma-rust | 0.1.7 | `Apache-2.0` | Apache-2.0 | L0011 |
| lzma-sys | 0.1.20 | `MIT/Apache-2.0` | MIT | L0158 |
| mach2 | 0.4.3 | `BSD-2-Clause OR MIT OR Apache-2.0` | MIT | L0159 |
| md-5 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0160 |
| md4 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0161 |
| memchr | 2.8.3 | `Unlicense OR MIT` | MIT | L0031, L0043 |
| memmap2 | 0.9.11 | `MIT OR Apache-2.0` | MIT | L0162 |
| memoffset | 0.9.1 | `MIT` | MIT | L0163 |
| minimal-lexical | 0.2.1 | `MIT/Apache-2.0` | MIT | L0037 |
| miniz_oxide | 0.8.9 | `MIT OR Zlib OR Apache-2.0` | MIT | L0164, L0165 |
| mio | 1.2.4 | `MIT` | MIT | L0166 |
| moxcms | 0.8.1 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 | L0012 |
| multiversion_no_op | 1.0.0 | `Apache-2.0 OR MIT` | MIT | L0111 |
| mutate_once | 0.1.2 | `BSD-2-Clause` | BSD-2-Clause | L0023 |
| naga | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0167 |
| naga-types | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0167 |
| ndk | 0.8.0 | `MIT OR Apache-2.0` | MIT | L0168 |
| ndk | 0.9.0 | `MIT OR Apache-2.0` | MIT | L0168 |
| ndk-context | 0.1.1 | `MIT OR Apache-2.0` | MIT | L0169 |
| ndk-sys | 0.5.0+25.2.9519653 | `MIT OR Apache-2.0` | MIT | L0169 |
| ndk-sys | 0.6.0+11769913 | `MIT OR Apache-2.0` | MIT | L0169 |
| nohash-hasher | 0.2.0 | `Apache-2.0 OR MIT` | MIT | L0170 |
| nom | 7.1.3 | `MIT` | MIT | L0171 |
| nom | 8.0.0 | `MIT` | MIT | L0171 |
| normpath | 1.5.2 | `MIT OR Apache-2.0` | MIT | L0172, L0020 |
| nt-time | 0.8.1 | `Apache-2.0 OR MIT` | MIT | L0173 |
| num | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0058 |
| num-bigint | 0.4.8 | `MIT OR Apache-2.0` | MIT | L0058 |
| num-complex | 0.4.6 | `MIT OR Apache-2.0` | MIT | L0058 |
| num-conv | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0174 |
| num-derive | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0058 |
| num-integer | 0.1.47 | `MIT OR Apache-2.0` | MIT | L0058 |
| num-iter | 0.1.46 | `MIT OR Apache-2.0` | MIT | L0058 |
| num-rational | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0058 |
| num-traits | 0.2.19 | `MIT OR Apache-2.0` | MIT | L0058 |
| num_enum | 0.7.6 | `BSD-3-Clause OR MIT OR Apache-2.0` | MIT | L0037 |
| num_enum_derive | 0.7.6 | `BSD-3-Clause OR MIT OR Apache-2.0` | MIT | L0037 |
| objc-sys | 0.3.5 | `MIT` | MIT | L0062 |
| objc2 | 0.5.2 | `MIT` | MIT | L0061 |
| objc2 | 0.6.5 | `MIT` | MIT | L0062 |
| objc2-app-kit | 0.2.2 | `MIT` | MIT | L0175 |
| objc2-app-kit | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0175 |
| objc2-cloud-kit | 0.2.2 | `MIT` | MIT | L0176 |
| objc2-contacts | 0.2.2 | `MIT` | MIT | L0177 |
| objc2-core-data | 0.2.2 | `MIT` | MIT | L0178 |
| objc2-core-foundation | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0179 |
| objc2-core-graphics | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0180 |
| objc2-core-image | 0.2.2 | `MIT` | MIT | L0181 |
| objc2-core-location | 0.2.2 | `MIT` | MIT | L0182 |
| objc2-encode | 4.1.0 | `MIT` | MIT | L0062 |
| objc2-foundation | 0.2.2 | `MIT` | MIT | L0183 |
| objc2-foundation | 0.3.2 | `MIT` | MIT | L0183 |
| objc2-io-surface | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0184 |
| objc2-link-presentation | 0.2.2 | `MIT` | MIT | L0185 |
| objc2-metal | 0.2.2 | `MIT` | MIT | L0186 |
| objc2-quartz-core | 0.2.2 | `MIT` | MIT | L0187 |
| objc2-symbols | 0.2.2 | `MIT` | MIT | L0188 |
| objc2-ui-kit | 0.2.2 | `MIT` | MIT | L0189 |
| objc2-ui-kit | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0189 |
| objc2-uniform-type-identifiers | 0.2.2 | `MIT` | MIT | L0190 |
| objc2-user-notifications | 0.2.2 | `MIT` | MIT | L0191 |
| oboe | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0013 |
| oboe-sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0013 |
| once_cell | 1.21.4 | `MIT OR Apache-2.0` | MIT | L0037 |
| opener | 0.8.5 | `MIT OR Apache-2.0` | MIT | L0046, L0192 |
| orbclient | 0.3.55 | `MIT` | MIT | L0193 |
| ordered-stream | 0.2.0 | `MIT OR Apache-2.0` | MIT | L0037 |
| os_pipe | 1.2.4 | `MIT` | MIT | L0194 |
| owned_ttf_parser | 0.25.1 | `Apache-2.0` | Apache-2.0 | L0001 |
| parking | 2.2.1 | `Apache-2.0 OR MIT` | MIT | L0037, L0014 |
| parking_lot | 0.12.5 | `MIT OR Apache-2.0` | MIT | L0155 |
| parking_lot_core | 0.9.12 | `MIT OR Apache-2.0` | MIT | L0155 |
| pbkdf2 | 0.12.2 | `MIT OR Apache-2.0` | MIT | L0195 |
| pbkdf2 | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0195 |
| peniko | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0122 |
| percent-encoding | 2.3.2 | `MIT OR Apache-2.0` | MIT | L0098 |
| petgraph | 0.8.3 | `MIT OR Apache-2.0` | MIT | L0033, L0085 |
| phf | 0.14.0 | `MIT` | MIT | L0196 |
| phf_generator | 0.14.0 | `MIT` | MIT | L0196 |
| phf_macros | 0.14.0 | `MIT` | MIT | L0196 |
| phf_shared | 0.14.0 | `MIT` | MIT | L0196 |
| pico-args | 0.5.0 | `MIT` | MIT | L0197 |
| pin-project | 1.1.13 | `Apache-2.0 OR MIT` | MIT | L0037 |
| pin-project-internal | 1.1.13 | `Apache-2.0 OR MIT` | MIT | L0037 |
| pin-project-lite | 0.2.17 | `Apache-2.0 OR MIT` | MIT | L0037 |
| piper | 0.2.5 | `MIT OR Apache-2.0` | MIT | L0037 |
| pkg-config | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0071 |
| plain | 0.2.3 | `MIT/Apache-2.0` | MIT | L0198 |
| png | 0.18.1 | `MIT OR Apache-2.0` | MIT | L0199 |
| polling | 3.11.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| polycool | 0.4.0 | `MIT OR Apache-2.0` | MIT | L0122 |
| polyval | 0.7.3 | `Apache-2.0 OR MIT` | MIT | L0041 |
| portable-atomic | 1.15.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| portable-atomic-util | 0.2.8 | `Apache-2.0 OR MIT` | MIT | L0037 |
| powerfmt | 0.2.0 | `MIT OR Apache-2.0` | MIT | L0200 |
| proc-macro-crate | 3.5.0 | `MIT OR Apache-2.0` | MIT | L0037 |
| proc-macro2 | 1.0.107 | `MIT OR Apache-2.0` | MIT | L0037 |
| profiling | 1.0.18 | `MIT OR Apache-2.0` | MIT | L0201 |
| pxfm | 0.1.30 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 | L0012 |
| quick-error | 2.0.1 | `MIT/Apache-2.0` | MIT | L0202 |
| quick-xml | 0.41.0 | `MIT` | MIT | L0203 |
| quote | 1.0.47 | `MIT OR Apache-2.0` | MIT | L0037 |
| r-efi | 5.3.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | MIT | L0204 |
| r-efi | 6.0.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | MIT | L0204 |
| rand_core | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0205 |
| raw-window-handle | 0.6.2 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0206 |
| read-fonts | 0.46.0 | `MIT OR Apache-2.0` | MIT | L0127 |
| redox_syscall | 0.4.1 | `MIT` | MIT | L0207 |
| redox_syscall | 0.5.18 | `MIT` | MIT | L0207 |
| redox_syscall | 0.9.2 | `MIT` | MIT | L0207 |
| regex | 1.13.2 | `MIT OR Apache-2.0` | MIT | L0058 |
| regex-automata | 0.4.19 | `MIT OR Apache-2.0` | MIT | L0058 |
| regex-syntax | 0.8.12 | `MIT OR Apache-2.0` | MIT | L0058 |
| renderdoc-sys | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0208 |
| resvg | 0.50.0 | `Apache-2.0 OR MIT` | MIT | L0209 |
| rgb | 0.8.53 | `MIT` | MIT | L0210 |
| roxmltree | 0.21.3 | `MIT OR Apache-2.0` | MIT | L0211 |
| rusqlite | 0.31.0 | `MIT` | MIT | L0153 |
| rustc-hash | 1.1.0 | `Apache-2.0/MIT` | MIT | L0037 |
| rustc-hash | 2.1.3 | `Apache-2.0 OR MIT` | MIT | L0037 |
| rustc_version | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0155 |
| rustix | 0.38.44 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0037 |
| rustix | 1.1.4 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0037 |
| rustversion | 1.0.23 | `MIT OR Apache-2.0` | MIT | L0037 |
| same-file | 1.0.6 | `Unlicense/MIT` | MIT | L0031, L0212 |
| scoped-tls | 1.0.1 | `MIT/Apache-2.0` | MIT | L0071 |
| scopeguard | 1.2.0 | `MIT OR Apache-2.0` | MIT | L0213 |
| secret-service | 5.2.0 | `MIT OR Apache-2.0` | MIT | L0214 |
| security-framework | 3.7.0 | `MIT OR Apache-2.0` | MIT | L0215 |
| security-framework-sys | 2.17.0 | `MIT OR Apache-2.0` | MIT | L0215 |
| self_cell | 1.3.0 | `Apache-2.0 OR GPL-2.0-only` | Apache-2.0 | L0003 |
| semver | 1.0.28 | `MIT OR Apache-2.0` | MIT | L0037 |
| send_wrapper | 0.6.0 | `MIT/Apache-2.0` | MIT | L0037 |
| serde | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0037 |
| serde_core | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0037 |
| serde_derive | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0037 |
| serde_json | 1.0.157 | `MIT OR Apache-2.0` | MIT | L0037 |
| serde_repr | 0.1.21 | `MIT OR Apache-2.0` | MIT | L0037 |
| serde_spanned | 1.1.3 | `MIT OR Apache-2.0` | MIT | L0216 |
| sevenz-rust | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| sha1 | 0.10.7 | `MIT OR Apache-2.0` | MIT | L0217 |
| sha1 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0160 |
| sha2 | 0.10.9 | `MIT OR Apache-2.0` | MIT | L0217 |
| sha2 | 0.11.3 | `MIT OR Apache-2.0` | MIT | L0160 |
| shlex | 1.3.0 | `MIT OR Apache-2.0` | MIT | L0218 |
| shlex | 2.0.1 | `MIT OR Apache-2.0` | MIT | L0218 |
| signal-hook-registry | 1.4.8 | `MIT OR Apache-2.0` | MIT | L0219 |
| simd-adler32 | 0.3.10 | `MIT` | MIT | L0220 |
| simd_cesu8 | 1.2.0 | `Apache-2.0 OR MIT` | MIT | L0037 |
| simdutf8 | 0.1.5 | `MIT OR Apache-2.0` | MIT | L0046 |
| simplecss | 0.2.2 | `Apache-2.0 OR MIT` | MIT | L0221 |
| siphasher | 1.0.3 | `MIT/Apache-2.0` | MIT | L0222 |
| skrifa | 0.49.0 | `MIT OR Apache-2.0` | MIT | L0127 |
| slab | 0.4.12 | `MIT` | MIT | L0223 |
| slotmap | 1.1.1 | `Zlib` | Zlib | L0275 |
| smallvec | 1.16.6 | `MIT OR Apache-2.0` | MIT | L0224 |
| smb2 | 0.44.0 | `MIT OR Apache-2.0` | MIT | L0225 |
| smithay-client-toolkit | 0.19.2 | `MIT` | MIT | L0068 |
| smithay-client-toolkit | 0.20.0 | `MIT` | MIT | L0068 |
| smithay-clipboard | 0.7.3 | `MIT` | MIT | L0226 |
| smol_str | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0037 |
| socket2 | 0.6.5 | `MIT OR Apache-2.0` | MIT | L0071 |
| stable_deref_trait | 1.2.1 | `MIT OR Apache-2.0` | MIT | L0227 |
| static_assertions | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0228 |
| strict-num | 0.1.1 | `MIT` | MIT | L0229 |
| subtle | 2.6.1 | `BSD-3-Clause` | BSD-3-Clause | L0026 |
| svgtypes | 0.16.2 | `Apache-2.0 OR MIT` | MIT | L0230 |
| syn | 2.0.119 | `MIT OR Apache-2.0` | MIT | L0037 |
| syn | 3.0.10 | `MIT OR Apache-2.0` | MIT | L0037 |
| synstructure | 0.13.2 | `MIT` | MIT | L0231 |
| tempfile | 3.27.0 | `MIT OR Apache-2.0` | MIT | L0232 |
| thiserror | 1.0.69 | `MIT OR Apache-2.0` | MIT | L0037 |
| thiserror | 2.0.20 | `MIT OR Apache-2.0` | MIT | L0037 |
| thiserror-impl | 1.0.69 | `MIT OR Apache-2.0` | MIT | L0037 |
| thiserror-impl | 2.0.20 | `MIT OR Apache-2.0` | MIT | L0037 |
| tiff | 0.11.3 | `MIT` | MIT | L0233 |
| time | 0.3.55 | `MIT OR Apache-2.0` | MIT | L0234 |
| time-core | 0.1.9 | `MIT OR Apache-2.0` | MIT | L0234 |
| time-macros | 0.2.32 | `MIT OR Apache-2.0` | MIT | L0234 |
| tiny-skia | 0.12.0 | `BSD-3-Clause` | BSD-3-Clause | L0027 |
| tiny-skia-path | 0.12.0 | `BSD-3-Clause` | BSD-3-Clause | L0027 |
| tokio | 1.54.2 | `MIT` | MIT | L0235 |
| toml | 1.2.3+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0216 |
| toml_datetime | 1.1.3+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0216 |
| toml_edit | 0.25.13+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0216 |
| toml_parser | 1.1.7+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0216 |
| toml_writer | 1.2.0+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0216 |
| tracing | 0.1.44 | `MIT` | MIT | L0236 |
| tracing-attributes | 0.1.31 | `MIT` | MIT | L0236 |
| tracing-core | 0.1.36 | `MIT` | MIT | L0236 |
| trash | 5.4.2 | `MIT` | MIT | L0237 |
| tree_magic_mini | 3.2.2 | `MIT` | MIT | L0238 |
| ttf-parser | 0.25.1 | `MIT OR Apache-2.0` | MIT | L0230 |
| type-map | 0.5.1 | `MIT/Apache-2.0` | MIT | L0239 |
| typenum | 1.20.1 | `MIT OR Apache-2.0` | MIT | L0034, L0240 |
| uds_windows | 1.2.1 | `MIT` | MIT | L0241 |
| unicode-general-category | 1.1.0 | `Apache-2.0` | Apache-2.0 | L0005 |
| unicode-ident | 1.0.24 | `(MIT OR Apache-2.0) AND Unicode-3.0` | MIT, Unicode-3.0 | L0037, L0271 |
| unicode-properties | 0.1.5 | `(MIT OR Apache-2.0) AND Unicode-3.0` | MIT, Unicode-3.0 | L0242, L0272 |
| unicode-segmentation | 1.13.3 | `MIT OR Apache-2.0` | MIT | L0242 |
| unicode-width | 0.1.14 | `MIT OR Apache-2.0` | MIT | L0242 |
| universal-hash | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0243 |
| urlencoding | 2.1.3 | `MIT` | MIT | L0244 |
| usvg | 0.50.0 | `Apache-2.0 OR MIT` | MIT | L0209 |
| uuid | 1.29.3 | `Apache-2.0 OR MIT` | MIT | L0245 |
| vcpkg | 0.2.15 | `MIT/Apache-2.0` | MIT | L0246 |
| vello_common | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0247 |
| vello_cpu | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0247 |
| version_check | 0.9.5 | `MIT/Apache-2.0` | MIT | L0248 |
| walkdir | 2.5.0 | `Unlicense/MIT` | MIT | L0031, L0043 |
| wasi | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0037 |
| wasip2 | 1.0.4+wasi-0.2.12 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0037 |
| wasm-bindgen | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0071 |
| wasm-bindgen-futures | 0.4.77 | `MIT OR Apache-2.0` | MIT | L0071 |
| wasm-bindgen-macro | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0071 |
| wasm-bindgen-macro-support | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0071 |
| wasm-bindgen-shared | 0.2.127 | `MIT OR Apache-2.0` | MIT | L0071 |
| wayland-backend | 0.3.17 | `MIT` | MIT | L0249 |
| wayland-client | 0.31.15 | `MIT` | MIT | L0249 |
| wayland-csd-frame | 0.3.0 | `MIT` | MIT | L0096 |
| wayland-cursor | 0.31.14 | `MIT` | MIT | L0249 |
| wayland-protocols | 0.32.13 | `MIT` | MIT | L0249, L0250 |
| wayland-protocols-experimental | 20250721.0.1 | `MIT` | MIT | L0249 |
| wayland-protocols-misc | 0.3.12 | `MIT` | MIT | L0249 |
| wayland-protocols-plasma | 0.3.12 | `MIT` | MIT | L0249 |
| wayland-protocols-wlr | 0.3.12 | `MIT` | MIT | L0249 |
| wayland-scanner | 0.31.11 | `MIT` | MIT | L0249 |
| wayland-sys | 0.31.11 | `MIT` | MIT | L0249 |
| web-sys | 0.3.104 | `MIT OR Apache-2.0` | MIT | L0071 |
| web-time | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0251 |
| weezl | 0.1.12 | `MIT OR Apache-2.0` | MIT | L0252 |
| wgpu | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0167 |
| wgpu-core | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0167 |
| wgpu-core-deps-windows-linux-android | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0167 |
| wgpu-hal | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0167 |
| wgpu-naga-bridge | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0167 |
| wgpu-types | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0167 |
| winapi-util | 0.1.11 | `Unlicense OR MIT` | MIT | L0031, L0212 |
| windows | 0.54.0 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows | 0.62.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-collections | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-core | 0.54.0 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-core | 0.62.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-future | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-implement | 0.60.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-interface | 0.59.3 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-link | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-native-keyring-store | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0048 |
| windows-numerics | 0.3.1 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-result | 0.1.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-result | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-strings | 0.5.1 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-sys | 0.45.0 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-sys | 0.52.0 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-sys | 0.59.0 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-sys | 0.61.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-targets | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-targets | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows-threading | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_aarch64_gnullvm | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_aarch64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_aarch64_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_aarch64_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_i686_gnu | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_i686_gnu | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_i686_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_i686_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_i686_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_x86_64_gnu | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_x86_64_gnu | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_x86_64_gnullvm | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_x86_64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_x86_64_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0253 |
| windows_x86_64_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0253 |
| winit | 0.30.13 | `Apache-2.0` | Apache-2.0 | L0005 |
| winnow | 1.0.4 | `MIT` | MIT | L0254 |
| winresource | 0.1.34 | `MIT` | MIT | L0255 |
| wit-bindgen | 0.57.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0037 |
| wl-clipboard-rs | 0.9.5 | `MIT OR Apache-2.0` | MIT | L0256 |
| x11-dl | 2.21.0 | `MIT` | MIT | L0037 |
| x11rb | 0.13.2 | `MIT OR Apache-2.0` | MIT | L0257 |
| x11rb-protocol | 0.13.2 | `MIT OR Apache-2.0` | MIT | L0257 |
| xcursor | 0.3.11 | `MIT` | MIT | L0258 |
| xkbcommon-dl | 0.4.2 | `MIT` | MIT | L0259 |
| xkeysym | 0.2.1 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0260 |
| xml-rs | 0.8.29 | `MIT` | MIT | L0261 |
| xz2 | 0.1.7 | `MIT/Apache-2.0` | MIT | L0158 |
| yoke | 0.8.3 | `Unicode-3.0` | Unicode-3.0 | L0273 |
| yoke-derive | 0.8.2 | `Unicode-3.0` | Unicode-3.0 | L0273 |
| zbus | 5.19.0 | `MIT` | MIT | L0262 |
| zbus-lockstep | 0.5.2 | `MIT` | MIT | L0037 |
| zbus-lockstep-macros | 0.5.2 | `MIT` | MIT | L0037 |
| zbus-secret-service-keyring-store | 1.0.1 | `MIT OR Apache-2.0` | MIT | L0048 |
| zbus_macros | 5.19.0 | `MIT` | MIT | L0262 |
| zbus_names | 4.3.5 | `MIT` | MIT | L0262 |
| zbus_xml | 5.2.1 | `MIT` | MIT | L0262 |
| zcheapstr | 1.4.0 | `MIT` | MIT | L0263 |
| zerocopy | 0.8.56 | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT | L0264 |
| zerocopy-derive | 0.8.56 | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT | L0264 |
| zerofrom | 0.1.8 | `Unicode-3.0` | Unicode-3.0 | L0273 |
| zerofrom-derive | 0.1.7 | `Unicode-3.0` | Unicode-3.0 | L0273 |
| zeroize | 1.9.0 | `Apache-2.0 OR MIT` | MIT | L0265 |
| zeroize_derive | 1.5.0 | `Apache-2.0 OR MIT` | MIT | L0041 |
| zip | 2.4.2 | `MIT` | MIT | L0266 |
| zmij | 1.0.23 | `MIT` | MIT | L0037 |
| zopfli | 0.8.3 | `Apache-2.0` | Apache-2.0 | L0015 |
| zstd | 0.13.3 | `MIT` | MIT | L0267 |
| zstd-safe | 7.2.4 | `MIT OR Apache-2.0` | MIT | L0035, L0267 |
| zstd-sys | 2.0.16+zstd.1.5.7 | `MIT/Apache-2.0` | MIT | L0035, L0267 |
| zune-core | 0.5.3 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0268 |
| zune-jpeg | 0.5.15 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0268 |
| zvariant | 5.15.1 | `MIT` | MIT | L0262 |
| zvariant_derive | 5.15.1 | `MIT` | MIT | L0262 |
| zvariant_utils | 4.2.0 | `MIT` | MIT | L0037 |

## Notice files and attributions

The following packages ship additional notice/attribution files (full text in `THIRD_PARTY_LICENSES.txt`):

- **atomic-waker 1.1.2** — L0017
- **cfg_aliases 0.2.2** — L0075
- **crossbeam-channel 0.5.16** — L0016
- **futures-lite 2.6.1** — L0017
- **normpath 1.5.2** — L0020
- **opener 0.8.5** — L0192
- **parking 2.2.1** — L0014

## Text index

| ID | License / notice kind | Used by | Source file |
|---|---|---|---|
| L0001 | Apache-2.0 | ab_glyph 0.2.32, ab_glyph_rasterizer 0.1.10, owned_ttf_parser 0.25.1 | LICENSE |
| L0002 | Apache-2.0 | accesskit_winit 0.34.3 | generated fallback (Apache-2.0) |
| L0003 | Apache-2.0 | clang-sys 1.9.1, codespan-reporting 0.13.1, cpal 0.15.3, self_cell 1.3.0, sevenz-rust 0.6.1 | LICENSE, LICENSE-APACHE, LICENSE.txt |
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
| L0028 | BSL-1.0 | clipboard-win 5.4.1 | generated fallback (BSL-1.0) |
| L0029 | BSL-1.0 | error-code 3.4.0 | LICENSE |
| L0030 | ISC | libloading 0.8.9 | LICENSE |
| L0031 | License | aho-corasick 1.1.5, byteorder 1.5.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.3, same-file 1.0.6, walkdir 2.5.0, winapi-util 0.1.11 | COPYING |
| L0032 | License | epaint_default_fonts 0.38.0 | egui-icons.txt |
| L0033 | License | petgraph 0.8.3 | LICENSE.md |
| L0034 | License | typenum 1.20.1 | LICENSE |
| L0035 | License | zstd-safe 7.2.4, zstd-sys 2.0.16+zstd.1.5.7 | LICENSE |
| L0036 | MIT | accesskit 0.25.2, accesskit_atspi_common 0.21.2, accesskit_consumer 0.39.3, accesskit_ios 0.3.0, accesskit_macos 0.27.3, accesskit_unix 0.24.2, accesskit_win… | generated fallback (MIT) |
| L0037 | MIT | adler2 2.0.1, async-channel 2.5.0, async-executor 1.14.0, async-io 2.6.0, async-lock 3.4.2, async-process 2.5.0, async-recursion 1.1.1, async-signal 0.2.14, … | LICENSE, LICENSE-MIT, LICENSE-MIT.txt |
| L0038 | MIT | aead 0.6.1 | LICENSE-MIT |
| L0039 | MIT | aes 0.8.4 | LICENSE-MIT |
| L0040 | MIT | aes 0.9.4 | LICENSE-MIT |
| L0041 | MIT | aes-gcm 0.11.1, ghash 0.6.0, polyval 0.7.3, zeroize_derive 1.5.0 | LICENSE-MIT |
| L0042 | MIT | ahash 0.8.12 | LICENSE-MIT |
| L0043 | MIT | aho-corasick 1.1.5, byteorder 1.5.0, byteorder-lite 0.1.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.3, walkdir 2.5.0 | LICENSE-MIT |
| L0044 | MIT | alsa 0.9.1 | LICENSE-MIT |
| L0045 | MIT | alsa-sys 0.3.1 | LICENSE |
| L0046 | MIT | android-activity 0.6.1, color 0.3.3, half 2.7.1, linebender_resource_handle 0.1.1, opener 0.8.5, simdutf8 0.1.5 | LICENSE-MIT |
| L0047 | MIT | android-properties 0.2.2 | LICENSE |
| L0048 | MIT | apple-native-keyring-store 1.0.3, keyring 4.2.0, keyring-core 1.1.0, windows-native-keyring-store 1.1.0, zbus-secret-service-keyring-store 1.0.1 | LICENSE-MIT |
| L0049 | MIT | arbitrary 1.4.2, derive_arbitrary 1.4.2 | LICENSE-MIT |
| L0050 | MIT | arboard 3.7.0 | LICENSE-MIT.txt |
| L0051 | MIT | arrayvec 0.7.8 | LICENSE-MIT |
| L0052 | MIT | as-raw-xcb-connection 1.0.1 | LICENSE-MIT |
| L0053 | MIT | async-broadcast 0.7.2 | LICENSE-MIT |
| L0054 | MIT | atspi 0.29.0, atspi-common 0.13.0, atspi-proxies 0.13.0 | LICENSE-MIT.txt |
| L0055 | MIT | autocfg 1.5.1 | LICENSE-MIT |
| L0056 | MIT | bit-set 0.10.0 | LICENSE-MIT |
| L0057 | MIT | bit-set 0.6.0, bit-vec 0.7.0, bit-vec 0.9.1 | LICENSE-MIT |
| L0058 | MIT | bitflags 1.3.2, bitflags 2.13.1, glob 0.3.4, log 0.4.35, num 0.4.3, num-bigint 0.4.8, num-complex 0.4.6, num-derive 0.4.2, num-integer 0.1.47, num-iter 0.1.4… | LICENSE-MIT |
| L0059 | MIT | block-buffer 0.10.4 | LICENSE-MIT |
| L0060 | MIT | block-buffer 0.12.2, block-padding 0.4.2, dbl 0.5.0 | LICENSE-MIT |
| L0061 | MIT | block2 0.5.1, objc2 0.5.2 | generated fallback (MIT) |
| L0062 | MIT | block2 0.6.2, objc-sys 0.3.5, objc2 0.6.5, objc2-encode 4.1.0 | generated fallback (MIT) |
| L0063 | MIT | bstr 1.14.0 | LICENSE-MIT |
| L0064 | MIT | bumpalo 3.20.3 | LICENSE-MIT |
| L0065 | MIT | bytemuck 1.25.2, bytemuck_derive 1.12.0 | LICENSE-MIT |
| L0066 | MIT | bytes 1.12.1 | LICENSE |
| L0067 | MIT | bzip2 0.5.2, bzip2-sys 0.1.13+1.0.8 | LICENSE-MIT |
| L0068 | MIT | calloop 0.13.0, calloop 0.14.4, smithay-client-toolkit 0.19.2, smithay-client-toolkit 0.20.0 | LICENSE.txt |
| L0069 | MIT | calloop-wayland-source 0.3.0, calloop-wayland-source 0.4.1 | LICENSE.txt |
| L0070 | MIT | cbc 0.2.1, ctr 0.10.1 | LICENSE-MIT |
| L0071 | MIT | cc 1.4.3, cfg-if 1.0.4, filetime 0.2.29, filetime_creation 0.2.0, find-msvc-tools 0.1.11, jobserver 0.1.35, js-sys 0.3.104, pkg-config 0.3.34, scoped-tls 1.0… | LICENSE-MIT |
| L0072 | MIT | ccm 0.6.1, const-oid 0.10.3, cpufeatures 0.3.2 | LICENSE-MIT |
| L0073 | MIT | cesu8 1.1.0 | generated fallback (MIT) |
| L0074 | MIT | cexpr 0.6.0 | LICENSE-MIT |
| L0075 | MIT | cfg_aliases 0.2.2 | NOTICES.md |
| L0076 | MIT | cfg_aliases 0.2.2 | LICENSE |
| L0077 | MIT | cgl 0.3.2, core-foundation 0.10.1, core-foundation 0.9.4, core-foundation-sys 0.8.7, core-graphics 0.23.2, core-graphics-types 0.1.3, euclid 0.22.14 | LICENSE-MIT |
| L0078 | MIT | cipher 0.4.4 | LICENSE-MIT |
| L0079 | MIT | cipher 0.5.2 | LICENSE-MIT |
| L0080 | MIT | cmac 0.8.0, digest 0.10.7, hmac 0.12.1, hmac 0.13.0 | LICENSE-MIT |
| L0081 | MIT | cmov 0.5.4, hybrid-array 0.4.16 | LICENSE-MIT |
| L0082 | MIT | color_quant 1.1.0 | LICENSE |
| L0083 | MIT | combine 4.6.7 | LICENSE |
| L0084 | MIT | core_detect 1.0.0 | LICENSE-MIT |
| L0085 | MIT | coreaudio-rs 0.11.3, coreaudio-sys 0.2.18, either 1.19.0, itertools 0.13.0, itertools 0.15.0, petgraph 0.8.3 | LICENSE, LICENSE-MIT |
| L0086 | MIT | cpubits 0.1.1 | LICENSE-MIT |
| L0087 | MIT | cpufeatures 0.2.17 | LICENSE-MIT |
| L0088 | MIT | crc 3.4.0 | LICENSE-MIT |
| L0089 | MIT | crc-catalog 2.5.0 | generated fallback (MIT) |
| L0090 | MIT | crc32fast 1.5.0 | LICENSE-MIT |
| L0091 | MIT | crossbeam-channel 0.5.16, crossbeam-utils 0.8.22 | LICENSE-MIT |
| L0092 | MIT | crunchy 0.2.4 | LICENSE |
| L0093 | MIT | crypto-common 0.1.7 | LICENSE-MIT |
| L0094 | MIT | crypto-common 0.2.2 | LICENSE-MIT |
| L0095 | MIT | ctutils 0.4.9 | LICENSE-MIT |
| L0096 | MIT | cursor-icon 1.2.0, wayland-csd-frame 0.3.0 | LICENSE, LICENSE-MIT |
| L0097 | MIT | dasp_sample 0.11.0 | generated fallback (MIT) |
| L0098 | MIT | data-url 0.3.2, percent-encoding 2.3.2 | LICENSE-MIT |
| L0099 | MIT | deflate64 0.1.12 | LICENSE |
| L0100 | MIT | deranged 0.5.8 | LICENSE-MIT |
| L0101 | MIT | digest 0.11.3 | LICENSE-MIT |
| L0102 | MIT | dispatch 0.2.0 | generated fallback (MIT) |
| L0103 | MIT | dispatch2 0.3.1 | generated fallback (MIT) |
| L0104 | MIT | dlib 0.5.3 | LICENSE.txt |
| L0105 | MIT | document-features 0.2.12 | LICENSE-MIT |
| L0106 | MIT | downcast-rs 1.2.1 | LICENSE-MIT |
| L0107 | MIT | dpi 0.1.2 | LICENSE-LIBM-MIT |
| L0108 | MIT | ecolor 0.38.0 | generated fallback (MIT) |
| L0109 | MIT | eframe 0.38.0, egui 0.38.0, egui-winit 0.38.0, egui_glow 0.38.0, emath 0.38.0, epaint 0.38.0 | generated fallback (MIT) |
| L0110 | MIT | egui-wgpu 0.38.0 | generated fallback (MIT) |
| L0111 | MIT | encoding_rs 0.8.44, multiversion_no_op 1.0.0 | LICENSE-MIT |
| L0112 | MIT | enumflags2 0.7.12 | LICENSE-MIT |
| L0113 | MIT | enumflags2_derive 0.7.12 | LICENSE-MIT |
| L0114 | MIT | epaint_default_fonts 0.38.0 | Hack-Regular.txt |
| L0115 | MIT | epaint_default_fonts 0.38.0 | emoji-icon-font-mit-license.txt |
| L0116 | MIT | equivalent 1.0.2 | LICENSE-MIT |
| L0117 | MIT | errno 0.3.14 | LICENSE-MIT |
| L0118 | MIT | fallible-iterator 0.3.0 | LICENSE-MIT |
| L0119 | MIT | fallible-streaming-iterator 0.1.9 | LICENSE-MIT |
| L0120 | MIT | fax 0.2.7 | LICENSE |
| L0121 | MIT | fdeflate 0.3.7, image 0.25.10, image-webp 0.2.4 | LICENSE-MIT |
| L0122 | MIT | fearless_simd 1.3.0, kurbo 0.13.1, peniko 0.6.1, polycool 0.4.0 | LICENSE-MIT |
| L0123 | MIT | fearless_simd_macros 0.1.0 | LICENSE-MIT |
| L0124 | MIT | fixedbitset 0.5.9 | LICENSE-MIT |
| L0125 | MIT | flate2 1.1.9 | LICENSE-MIT |
| L0126 | MIT | float-cmp 0.9.0 | LICENSE |
| L0127 | MIT | font-types 0.12.7, read-fonts 0.46.0, skrifa 0.49.0 | LICENSE-MIT |
| L0128 | MIT | foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1 | LICENSE-MIT |
| L0129 | MIT | futures-core 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-task 0.3.34, futures-util 0.3.34 | LICENSE-MIT |
| L0130 | MIT | generic-array 0.14.7 | LICENSE |
| L0131 | MIT | getrandom 0.3.4 | LICENSE-MIT |
| L0132 | MIT | getrandom 0.4.3 | LICENSE-MIT |
| L0133 | MIT | gif 0.14.2 | LICENSE-MIT |
| L0134 | MIT | glifo 0.5.0 | LICENSE-MIT |
| L0135 | MIT | glutin-winit 0.5.0 | LICENSE |
| L0136 | MIT | guillotiere 0.7.0 | LICENSE-MIT |
| L0137 | MIT | harfrust 0.15.0 | LICENSE |
| L0138 | MIT | hashbrown 0.14.5, hashbrown 0.15.5, hashbrown 0.17.1 | LICENSE-MIT |
| L0139 | MIT | hashlink 0.9.1 | LICENSE-MIT |
| L0140 | MIT | hex 0.4.3 | LICENSE-MIT |
| L0141 | MIT | hkdf 0.13.0 | LICENSE-MIT |
| L0142 | MIT | imagesize 0.15.0 | LICENSE |
| L0143 | MIT | indexmap 2.14.0 | LICENSE-MIT |
| L0144 | MIT | inout 0.1.4 | LICENSE-MIT |
| L0145 | MIT | inout 0.2.6 | LICENSE-MIT |
| L0146 | MIT | jni 0.21.1 | LICENSE-MIT |
| L0147 | MIT | jni 0.22.4 | generated fallback (MIT) |
| L0148 | MIT | jni-macros 0.22.4 | generated fallback (MIT) |
| L0149 | MIT | jni-sys 0.3.1, jni-sys 0.4.1 | LICENSE-MIT |
| L0150 | MIT | jni-sys-macros 0.4.1 | generated fallback (MIT) |
| L0151 | MIT | libc 0.2.189 | LICENSE-MIT |
| L0152 | MIT | libredox 0.1.20 | LICENSE |
| L0153 | MIT | libsqlite3-sys 0.28.0, rusqlite 0.31.0 | LICENSE |
| L0154 | MIT | litrs 1.0.0 | LICENSE-MIT |
| L0155 | MIT | lock_api 0.4.14, parking_lot 0.12.5, parking_lot_core 0.9.12, rustc_version 0.4.1 | LICENSE-MIT |
| L0156 | MIT | lz4rip 0.12.20, lz4rip-core 0.7.2, lz4rip-decode 0.11.8, lz4rip-encode 0.10.27 | LICENSE |
| L0157 | MIT | lzma-rs 0.3.0 | LICENSE |
| L0158 | MIT | lzma-sys 0.1.20, xz2 0.1.7 | LICENSE-MIT |
| L0159 | MIT | mach2 0.4.3 | LICENSE-MIT |
| L0160 | MIT | md-5 0.11.0, sha1 0.11.0, sha2 0.11.3 | LICENSE-MIT |
| L0161 | MIT | md4 0.11.0 | LICENSE-MIT |
| L0162 | MIT | memmap2 0.9.11 | LICENSE-MIT |
| L0163 | MIT | memoffset 0.9.1 | LICENSE |
| L0164 | MIT | miniz_oxide 0.8.9 | LICENSE |
| L0165 | MIT | miniz_oxide 0.8.9 | LICENSE-MIT.md |
| L0166 | MIT | mio 1.2.4 | LICENSE |
| L0167 | MIT | naga 30.0.2, naga-types 30.0.2, wgpu 30.0.2, wgpu-core 30.0.2, wgpu-core-deps-windows-linux-android 30.0.2, wgpu-hal 30.0.2, wgpu-naga-bridge 30.0.2, wgpu-ty… | LICENSE.MIT |
| L0168 | MIT | ndk 0.8.0, ndk 0.9.0 | generated fallback (MIT) |
| L0169 | MIT | ndk-context 0.1.1, ndk-sys 0.5.0+25.2.9519653, ndk-sys 0.6.0+11769913 | generated fallback (MIT) |
| L0170 | MIT | nohash-hasher 0.2.0 | LICENSE-MIT |
| L0171 | MIT | nom 7.1.3, nom 8.0.0 | LICENSE |
| L0172 | MIT | normpath 1.5.2 | LICENSE-MIT |
| L0173 | MIT | nt-time 0.8.1 | generated fallback (MIT) |
| L0174 | MIT | num-conv 0.2.2 | LICENSE-MIT |
| L0175 | MIT | objc2-app-kit 0.2.2, objc2-app-kit 0.3.2 | generated fallback (MIT) |
| L0176 | MIT | objc2-cloud-kit 0.2.2 | generated fallback (MIT) |
| L0177 | MIT | objc2-contacts 0.2.2 | generated fallback (MIT) |
| L0178 | MIT | objc2-core-data 0.2.2 | generated fallback (MIT) |
| L0179 | MIT | objc2-core-foundation 0.3.2 | generated fallback (MIT) |
| L0180 | MIT | objc2-core-graphics 0.3.2 | generated fallback (MIT) |
| L0181 | MIT | objc2-core-image 0.2.2 | generated fallback (MIT) |
| L0182 | MIT | objc2-core-location 0.2.2 | generated fallback (MIT) |
| L0183 | MIT | objc2-foundation 0.2.2, objc2-foundation 0.3.2 | generated fallback (MIT) |
| L0184 | MIT | objc2-io-surface 0.3.2 | generated fallback (MIT) |
| L0185 | MIT | objc2-link-presentation 0.2.2 | generated fallback (MIT) |
| L0186 | MIT | objc2-metal 0.2.2 | generated fallback (MIT) |
| L0187 | MIT | objc2-quartz-core 0.2.2 | generated fallback (MIT) |
| L0188 | MIT | objc2-symbols 0.2.2 | generated fallback (MIT) |
| L0189 | MIT | objc2-ui-kit 0.2.2, objc2-ui-kit 0.3.2 | generated fallback (MIT) |
| L0190 | MIT | objc2-uniform-type-identifiers 0.2.2 | generated fallback (MIT) |
| L0191 | MIT | objc2-user-notifications 0.2.2 | generated fallback (MIT) |
| L0192 | MIT | opener 0.8.5 | LICENSE-THIRD-PARTY |
| L0193 | MIT | orbclient 0.3.55 | LICENSE |
| L0194 | MIT | os_pipe 1.2.4 | LICENSE |
| L0195 | MIT | pbkdf2 0.12.2, pbkdf2 0.13.0 | LICENSE-MIT |
| L0196 | MIT | phf 0.14.0, phf_generator 0.14.0, phf_macros 0.14.0, phf_shared 0.14.0 | LICENSE |
| L0197 | MIT | pico-args 0.5.0 | LICENSE |
| L0198 | MIT | plain 0.2.3 | LICENSE-MIT |
| L0199 | MIT | png 0.18.1 | LICENSE-MIT |
| L0200 | MIT | powerfmt 0.2.0 | LICENSE-MIT |
| L0201 | MIT | profiling 1.0.18 | generated fallback (MIT) |
| L0202 | MIT | quick-error 2.0.1 | LICENSE-MIT |
| L0203 | MIT | quick-xml 0.41.0 | LICENSE-MIT.md |
| L0204 | MIT | r-efi 5.3.0, r-efi 6.0.0 | generated fallback (MIT) |
| L0205 | MIT | rand_core 0.10.1 | LICENSE-MIT |
| L0206 | MIT | raw-window-handle 0.6.2 | LICENSE-MIT.md |
| L0207 | MIT | redox_syscall 0.4.1, redox_syscall 0.5.18, redox_syscall 0.9.2 | LICENSE |
| L0208 | MIT | renderdoc-sys 1.1.0 | LICENSE-MIT |
| L0209 | MIT | resvg 0.50.0, usvg 0.50.0 | LICENSE-MIT |
| L0210 | MIT | rgb 0.8.53 | LICENSE |
| L0211 | MIT | roxmltree 0.21.3 | LICENSE-MIT |
| L0212 | MIT | same-file 1.0.6, winapi-util 0.1.11 | LICENSE-MIT |
| L0213 | MIT | scopeguard 1.2.0 | LICENSE-MIT |
| L0214 | MIT | secret-service 5.2.0 | LICENSE-MIT |
| L0215 | MIT | security-framework 3.7.0, security-framework-sys 2.17.0 | LICENSE-MIT |
| L0216 | MIT | serde_spanned 1.1.3, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.13+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, toml_writer 1.2.0+spe… | LICENSE-MIT |
| L0217 | MIT | sha1 0.10.7, sha2 0.10.9 | LICENSE-MIT |
| L0218 | MIT | shlex 1.3.0, shlex 2.0.1 | LICENSE-MIT |
| L0219 | MIT | signal-hook-registry 1.4.8 | LICENSE-MIT |
| L0220 | MIT | simd-adler32 0.3.10 | LICENSE.md |
| L0221 | MIT | simplecss 0.2.2 | LICENSE-MIT |
| L0222 | MIT | siphasher 1.0.3 | generated fallback (MIT) |
| L0223 | MIT | slab 0.4.12 | LICENSE |
| L0224 | MIT | smallvec 1.16.6 | LICENSE-MIT |
| L0225 | MIT | smb2 0.44.0 | LICENSE-MIT |
| L0226 | MIT | smithay-clipboard 0.7.3 | LICENSE |
| L0227 | MIT | stable_deref_trait 1.2.1 | LICENSE-MIT |
| L0228 | MIT | static_assertions 1.1.0 | LICENSE-MIT |
| L0229 | MIT | strict-num 0.1.1 | LICENSE |
| L0230 | MIT | svgtypes 0.16.2, ttf-parser 0.25.1 | LICENSE-MIT |
| L0231 | MIT | synstructure 0.13.2 | LICENSE |
| L0232 | MIT | tempfile 3.27.0 | LICENSE-MIT |
| L0233 | MIT | tiff 0.11.3 | LICENSE |
| L0234 | MIT | time 0.3.55, time-core 0.1.9, time-macros 0.2.32 | LICENSE-MIT |
| L0235 | MIT | tokio 1.54.2 | LICENSE |
| L0236 | MIT | tracing 0.1.44, tracing-attributes 0.1.31, tracing-core 0.1.36 | LICENSE |
| L0237 | MIT | trash 5.4.2 | LICENSE.txt |
| L0238 | MIT | tree_magic_mini 3.2.2 | LICENSE |
| L0239 | MIT | type-map 0.5.1 | LICENSE-MIT |
| L0240 | MIT | typenum 1.20.1 | LICENSE-MIT |
| L0241 | MIT | uds_windows 1.2.1 | LICENSE |
| L0242 | MIT | unicode-properties 0.1.5, unicode-segmentation 1.13.3, unicode-width 0.1.14 | LICENSE-MIT |
| L0243 | MIT | universal-hash 0.6.1 | LICENSE-MIT |
| L0244 | MIT | urlencoding 2.1.3 | LICENSE |
| L0245 | MIT | uuid 1.29.3 | LICENSE-MIT |
| L0246 | MIT | vcpkg 0.2.15 | LICENSE-MIT |
| L0247 | MIT | vello_common 0.4.0, vello_cpu 0.4.0 | LICENSE-MIT |
| L0248 | MIT | version_check 0.9.5 | LICENSE-MIT |
| L0249 | MIT | wayland-backend 0.3.17, wayland-client 0.31.15, wayland-cursor 0.31.14, wayland-protocols 0.32.13, wayland-protocols-experimental 20250721.0.1, wayland-proto… | LICENSE.txt |
| L0250 | MIT | wayland-protocols 0.32.13 | COPYING |
| L0251 | MIT | web-time 1.1.0 | LICENSE-MIT |
| L0252 | MIT | weezl 0.1.12 | LICENSE-MIT |
| L0253 | MIT | windows 0.54.0, windows 0.62.2, windows-collections 0.3.2, windows-core 0.54.0, windows-core 0.62.2, windows-future 0.3.2, windows-implement 0.60.2, windows-… | license-mit |
| L0254 | MIT | winnow 1.0.4 | LICENSE-MIT |
| L0255 | MIT | winresource 0.1.34 | LICENSE |
| L0256 | MIT | wl-clipboard-rs 0.9.5 | LICENSE-MIT |
| L0257 | MIT | x11rb 0.13.2, x11rb-protocol 0.13.2 | LICENSE-MIT |
| L0258 | MIT | xcursor 0.3.11 | LICENSE |
| L0259 | MIT | xkbcommon-dl 0.4.2 | LICENSE |
| L0260 | MIT | xkeysym 0.2.1 | LICENSE-MIT |
| L0261 | MIT | xml-rs 0.8.29 | LICENSE |
| L0262 | MIT | zbus 5.19.0, zbus_macros 5.19.0, zbus_names 4.3.5, zbus_xml 5.2.1, zvariant 5.15.1, zvariant_derive 5.15.1 | LICENSE |
| L0263 | MIT | zcheapstr 1.4.0 | LICENSE |
| L0264 | MIT | zerocopy 0.8.56, zerocopy-derive 0.8.56 | LICENSE-MIT |
| L0265 | MIT | zeroize 1.9.0 | LICENSE-MIT |
| L0266 | MIT | zip 2.4.2 | LICENSE |
| L0267 | MIT | zstd 0.13.3, zstd-safe 7.2.4, zstd-sys 2.0.16+zstd.1.5.7 | LICENSE, LICENSE.Mit |
| L0268 | MIT | zune-core 0.5.3, zune-jpeg 0.5.15 | LICENSE-MIT |
| L0269 | OFL-1.1 | epaint_default_fonts 0.38.0 | OFL.txt |
| L0270 | Ubuntu-font-1.0 | epaint_default_fonts 0.38.0 | UFL.txt |
| L0271 | Unicode-3.0 | unicode-ident 1.0.24 | LICENSE-UNICODE |
| L0272 | Unicode-3.0 | unicode-properties 0.1.5 | LICENSE-UNICODE |
| L0273 | Unicode-3.0 | yoke 0.8.3, yoke-derive 0.8.2, zerofrom 0.1.8, zerofrom-derive 0.1.7 | LICENSE |
| L0274 | Zlib | foldhash 0.1.5, foldhash 0.2.0 | LICENSE |
| L0275 | Zlib | slotmap 1.1.1 | LICENSE |

---

Generated by `scripts/generate_third_party_notices.py` from `Cargo.lock`. Re-run after updating dependencies.
