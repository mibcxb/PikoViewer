# Third-Party Notices

PikoViewer (微图) is licensed under the **Apache License 2.0**. This file lists third-party Rust crates and bundled assets used by PikoViewer and the license texts that apply to them.

The inventory is generated from `Cargo.lock` (including build, development and cross-platform dependencies; PikoViewer itself is excluded from the package count). For crates that offer a choice of licenses (`OR`), PikoViewer uses the permissive option(s) listed under **Selected licenses** below; GPL/LGPL alternatives are not elected. All full license and notice texts are bundled in [`THIRD_PARTY_LICENSES.txt`](THIRD_PARTY_LICENSES.txt).

- Third-party packages: **670**
- Unique license/notice texts: **340**
- Packages with generated canonical fallback text: **73** (published crates that omit license files)

Selected license summary:

| Selected license | Packages |
|---|---:|
| MIT | 600 |
| Apache-2.0 | 34 |
| Unicode-3.0 | 20 |
| BSD-3-Clause | 7 |
| ISC | 4 |
| BSD-2-Clause | 3 |
| Zlib | 3 |
| BSL-1.0 | 2 |
| CDLA-Permissive-2.0 | 1 |
| OFL-1.1 | 1 |
| Ubuntu-font-1.0 | 1 |
| bzip2-1.0.6 | 1 |

## Direct dependencies

| Crate | Version | Purpose | Declared license | Selected license(s) | License texts |
|---|---|---|---|---|---|
| [ab_glyph](https://github.com/alexheretic/ab-glyph) | 0.2.32 | Font loading and glyph rasterization | `Apache-2.0` | Apache-2.0 | L0001 |
| [arboard](https://github.com/1Password/arboard) | 3.7.0 | Clipboard image/text integration | `MIT OR Apache-2.0` | MIT | L0062 |
| [bzip2](https://github.com/trifectatechfoundation/bzip2-rs) | 0.6.1 | Pure-Rust bzip2 decompression for tar.bz2 | `MIT OR Apache-2.0` | MIT | L0087 |
| [cpal](https://github.com/rustaudio/cpal) | 0.15.3 | Cross-platform audio output | `Apache-2.0` | Apache-2.0 | L0003 |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.16 | Worker/channel communication | `MIT OR Apache-2.0` | MIT | L0110, L0021 |
| [dunce](https://gitlab.com/kornelski/dunce) | 1.0.5 | Windows path canonicalization | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0005 |
| [eframe](https://github.com/emilk/egui/tree/main/crates/eframe) | 0.38.0 | Application window and eframe runtime | `MIT OR Apache-2.0` | MIT | L0133 |
| [egui](https://github.com/emilk/egui) | 0.38.0 | Immediate-mode GUI framework | `MIT OR Apache-2.0` | MIT | L0133 |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | 0.8.44 | Legacy ZIP filename decoding (GBK/CP949 etc.) | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | MIT, BSD-3-Clause | L0136, L0033 |
| [flate2](https://github.com/rust-lang/flate2-rs) | 1.1.9 | Pure-Rust gzip decompression for tar.gz | `MIT OR Apache-2.0` | MIT | L0153 |
| [httpdate](https://github.com/pyfisch/httpdate) | 1.0.4 | WebDAV Last-Modified timestamp parsing | `MIT OR Apache-2.0` | MIT | L0177 |
| [image](https://github.com/image-rs/image) | 0.25.10 | Image decoding and encoding | `MIT OR Apache-2.0` | MIT | L0147 |
| [kamadak-exif](https://github.com/kamadak/exif-rs) | 0.6.2 | EXIF metadata parsing | `BSD-2-Clause` | BSD-2-Clause | L0028 |
| [keyring](https://github.com/open-source-cooperative/keyring-rs) | 4.2.0 | OS credential storage for saved remote passwords | `MIT OR Apache-2.0` | MIT | L0060 |
| [lzma-rust2](https://github.com/hasenbanck/lzma-rust2/) | 0.26.1 | Pure-Rust xz decompression for tar.xz | `Apache-2.0` | Apache-2.0 | L0003 |
| [opener](https://github.com/Seeker14491/opener) | 0.8.5 | Open files/URLs with default applications | `MIT OR Apache-2.0` | MIT | L0058, L0235 |
| [percent-encoding](https://github.com/servo/rust-url/) | 2.3.2 | WebDAV URL path encoding/decoding | `MIT OR Apache-2.0` | MIT | L0120 |
| [reqwest](https://github.com/seanmonstar/reqwest) | 0.12.28 | HTTP/WebDAV client with rustls TLS | `MIT OR Apache-2.0` | MIT | L0259 |
| [resvg](https://github.com/linebender/resvg) | 0.50.0 | SVG rendering and icon rasterization | `Apache-2.0 OR MIT` | MIT | L0260 |
| [roxmltree](https://github.com/RazrFalcon/roxmltree) | 0.21.3 | WebDAV PROPFIND XML parsing | `MIT OR Apache-2.0` | MIT | L0262 |
| [rusqlite](https://github.com/rusqlite/rusqlite) | 0.31.0 | SQLite thumbnail cache | `MIT` | MIT | L0194 |
| [russh](https://github.com/warp-tech/russh) | 0.66.2 | Pure-Rust SSH transport for SFTP | `Apache-2.0` | Apache-2.0 | L0016 |
| [russh-sftp](https://github.com/AspectUnk/russh-sftp) | 4.0.0 | SFTP protocol client | `Apache-2.0` | Apache-2.0 | L0003 |
| [serde](https://github.com/serde-rs/serde) | 1.0.229 | Settings/JSON serialization | `MIT OR Apache-2.0` | MIT | L0050 |
| [serde_json](https://github.com/serde-rs/json) | 1.0.157 | Settings and ffprobe JSON parsing | `MIT OR Apache-2.0` | MIT | L0050 |
| [sevenz-rust](https://github.com/dyz1990/sevenz-rust) | 0.6.1 | 7z archive reading | `Apache-2.0` | Apache-2.0 | L0003 |
| [sha2](https://github.com/RustCrypto/hashes) | 0.10.9 | Path/cache hashing | `MIT OR Apache-2.0` | MIT | L0272 |
| [smb2](https://github.com/vdavid/smb2) | 0.44.0 | Pure-Rust SMB2/3 client | `MIT OR Apache-2.0` | MIT | L0281 |
| [tar](https://github.com/composefs/tar-rs) | 0.4.47 | tar archive reading | `MIT OR Apache-2.0` | MIT | L0289 |
| [tempfile](https://github.com/Stebalien/tempfile) | 3.27.0 | Temporary files in tests (dev dependency) | `MIT OR Apache-2.0` | MIT | L0290 |
| [tokio](https://github.com/tokio-rs/tokio) | 1.54.2 | Async runtime for SMB/SFTP I/O | `MIT` | MIT | L0294 |
| [trash](https://github.com/Byron/trash-rs) | 5.4.2 | Move files to the system trash | `MIT` | MIT | L0300 |
| [url](https://github.com/servo/rust-url) | 2.5.9 | WebDAV URL parsing and manipulation | `MIT OR Apache-2.0` | MIT | L0120 |
| [walkdir](https://github.com/BurntSushi/walkdir) | 2.5.0 | Recursive directory search | `Unlicense/MIT` | MIT | L0044, L0055 |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61.2 | Windows platform APIs | `MIT OR Apache-2.0` | MIT | L0318 |
| [winresource](https://github.com/BenjaminRi/winresource) | 0.1.34 | Windows executable icon embedding (build script) | `MIT` | MIT | L0320 |
| [zip](https://github.com/zip-rs/zip2.git) | 2.4.2 | ZIP archive reading | `MIT` | MIT | L0331 |

## Runtime / bundled external components

- **FFmpeg / ffprobe** are optional external executables invoked at runtime for video/audio decoding; they are not bundled or linked into PikoViewer. Users install FFmpeg separately under its own license (LGPL/GPL depending on the build).
- **SQLite** is embedded through `rusqlite` / `libsqlite3-sys` (`bundled` feature). SQLite is in the public domain; the Rust bindings are MIT licensed (see inventory).
- **Bundled fonts in `epaint_default_fonts`** (Hack, Ubuntu Light, and optional icon/emoji fonts) retain their OFL-1.1 / Ubuntu Font Licence texts, included below and in `THIRD_PARTY_LICENSES.txt`.
- **PikoViewer UI (Sarasa Gothic SC Regular subset)** is bundled at `assets/fonts/SarasaGothicSC-Regular-Subset.ttf` under `OFL-1.1`; see [L0334] in `THIRD_PARTY_LICENSES.txt`.

## All third-party packages

| Package | Version | Declared license | Selected license(s) | License texts |
|---|---|---|---|---|
| ab_glyph | 0.2.32 | `Apache-2.0` | Apache-2.0 | L0001 |
| ab_glyph_rasterizer | 0.1.10 | `Apache-2.0` | Apache-2.0 | L0001 |
| accesskit | 0.25.2 | `MIT OR Apache-2.0` | MIT | L0049 |
| accesskit_atspi_common | 0.21.2 | `MIT OR Apache-2.0` | MIT | L0049 |
| accesskit_consumer | 0.39.3 | `MIT OR Apache-2.0` | MIT | L0049 |
| accesskit_ios | 0.3.0 | `MIT OR Apache-2.0` | MIT | L0049 |
| accesskit_macos | 0.27.3 | `MIT OR Apache-2.0` | MIT | L0049 |
| accesskit_unix | 0.24.2 | `MIT OR Apache-2.0` | MIT | L0049 |
| accesskit_windows | 0.35.3 | `MIT OR Apache-2.0` | MIT | L0049 |
| accesskit_winit | 0.34.3 | `Apache-2.0` | Apache-2.0 | L0002 |
| adler2 | 2.0.1 | `0BSD OR MIT OR Apache-2.0` | MIT | L0050 |
| aead | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0051 |
| aes | 0.9.4 | `MIT OR Apache-2.0` | MIT | L0052 |
| aes-gcm | 0.11.1 | `Apache-2.0 OR MIT` | MIT | L0053 |
| ahash | 0.8.12 | `MIT OR Apache-2.0` | MIT | L0054 |
| aho-corasick | 1.1.5 | `Unlicense OR MIT` | MIT | L0044, L0055 |
| alsa | 0.9.1 | `Apache-2.0/MIT` | MIT | L0056 |
| alsa-sys | 0.3.1 | `MIT` | MIT | L0057 |
| android-activity | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0058 |
| android-properties | 0.2.2 | `MIT` | MIT | L0059 |
| apple-native-keyring-store | 1.0.3 | `MIT OR Apache-2.0` | MIT | L0060 |
| arbitrary | 1.4.2 | `MIT OR Apache-2.0` | MIT | L0061 |
| arboard | 3.7.0 | `MIT OR Apache-2.0` | MIT | L0062 |
| argon2 | 0.6.0 | `MIT OR Apache-2.0` | MIT | L0063 |
| arrayref | 0.3.9 | `BSD-2-Clause` | BSD-2-Clause | L0027 |
| arrayvec | 0.7.8 | `MIT OR Apache-2.0` | MIT | L0064 |
| as-raw-xcb-connection | 1.0.1 | `MIT OR Apache-2.0` | MIT | L0065 |
| async-broadcast | 0.7.2 | `MIT OR Apache-2.0` | MIT | L0066 |
| async-channel | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| async-executor | 1.14.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| async-io | 2.6.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| async-lock | 3.4.2 | `Apache-2.0 OR MIT` | MIT | L0050 |
| async-process | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| async-recursion | 1.1.1 | `MIT OR Apache-2.0` | MIT | L0050 |
| async-signal | 0.2.14 | `Apache-2.0 OR MIT` | MIT | L0050 |
| async-task | 4.7.1 | `Apache-2.0 OR MIT` | MIT | L0050 |
| async-trait | 0.1.92 | `MIT OR Apache-2.0` | MIT | L0050 |
| atomic-waker | 1.1.2 | `Apache-2.0 OR MIT` | MIT | L0050, L0022 |
| atspi | 0.29.0 | `Apache-2.0 OR MIT` | MIT | L0067 |
| atspi-common | 0.13.0 | `Apache-2.0 OR MIT` | MIT | L0067 |
| atspi-proxies | 0.13.0 | `Apache-2.0 OR MIT` | MIT | L0067 |
| autocfg | 1.5.1 | `Apache-2.0 OR MIT` | MIT | L0068 |
| base16ct | 1.0.0 | `Apache-2.0 OR MIT` | MIT | L0069 |
| base64 | 0.22.1 | `MIT OR Apache-2.0` | MIT | L0070 |
| base64 | 0.23.1 | `MIT OR Apache-2.0` | MIT | L0071 |
| base64ct | 1.8.3 | `Apache-2.0 OR MIT` | MIT | L0072 |
| bcrypt-pbkdf | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0073 |
| bindgen | 0.72.1 | `BSD-3-Clause` | BSD-3-Clause | L0030 |
| bit-set | 0.10.0 | `Apache-2.0 OR MIT` | MIT | L0074 |
| bit-set | 0.6.0 | `MIT/Apache-2.0` | MIT | L0075 |
| bit-vec | 0.7.0 | `MIT/Apache-2.0` | MIT | L0075 |
| bit-vec | 0.9.1 | `Apache-2.0 OR MIT` | MIT | L0075 |
| bitflags | 1.3.2 | `MIT/Apache-2.0` | MIT | L0076 |
| bitflags | 2.13.2 | `MIT OR Apache-2.0` | MIT | L0076 |
| blake2 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0077 |
| block-buffer | 0.10.4 | `MIT OR Apache-2.0` | MIT | L0078 |
| block-buffer | 0.12.2 | `MIT OR Apache-2.0` | MIT | L0079 |
| block-padding | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0079 |
| block2 | 0.5.1 | `MIT` | MIT | L0080 |
| block2 | 0.6.2 | `MIT` | MIT | L0081 |
| blocking | 1.6.2 | `Apache-2.0 OR MIT` | MIT | L0050 |
| blowfish | 0.10.0 | `MIT OR Apache-2.0` | MIT | L0082 |
| bstr | 1.14.0 | `MIT OR Apache-2.0` | MIT | L0083 |
| bumpalo | 3.20.3 | `MIT OR Apache-2.0` | MIT | L0084 |
| bytemuck | 1.25.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0085 |
| bytemuck_derive | 1.12.0 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0085 |
| byteorder | 1.5.0 | `Unlicense OR MIT` | MIT | L0044, L0055 |
| byteorder-lite | 0.1.0 | `Unlicense OR MIT` | MIT | L0055 |
| bytes | 1.12.1 | `MIT` | MIT | L0086 |
| bzip2 | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0087 |
| calloop | 0.13.0 | `MIT` | MIT | L0088 |
| calloop | 0.14.4 | `MIT` | MIT | L0088 |
| calloop-wayland-source | 0.3.0 | `MIT` | MIT | L0089 |
| calloop-wayland-source | 0.4.1 | `MIT` | MIT | L0089 |
| cbc | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0090 |
| cc | 1.4.3 | `MIT OR Apache-2.0` | MIT | L0091 |
| ccm | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0092 |
| cesu8 | 1.1.0 | `Apache-2.0/MIT` | MIT | L0093 |
| cexpr | 0.6.0 | `Apache-2.0/MIT` | MIT | L0094 |
| cfg-if | 1.0.4 | `MIT OR Apache-2.0` | MIT | L0091 |
| cfg_aliases | 0.2.2 | `MIT` | MIT | L0096, L0095 |
| cgl | 0.3.2 | `MIT / Apache-2.0` | MIT | L0097 |
| chacha20 | 0.10.2 | `MIT OR Apache-2.0` | MIT | L0053 |
| chrono | 0.4.45 | `MIT OR Apache-2.0` | MIT | L0023 |
| cipher | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0098 |
| clang-sys | 1.9.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| clipboard-win | 5.4.1 | `BSL-1.0` | BSL-1.0 | L0037 |
| cmac | 0.8.0 | `MIT OR Apache-2.0` | MIT | L0099 |
| cmov | 0.5.4 | `Apache-2.0 OR MIT` | MIT | L0100 |
| codespan-reporting | 0.13.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| color | 0.3.3 | `Apache-2.0 OR MIT` | MIT | L0058 |
| color_quant | 1.1.0 | `MIT` | MIT | L0101 |
| combine | 4.6.7 | `MIT` | MIT | L0102 |
| concurrent-queue | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| const-oid | 0.10.3 | `Apache-2.0 OR MIT` | MIT | L0092 |
| core-foundation | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0097 |
| core-foundation | 0.9.4 | `MIT OR Apache-2.0` | MIT | L0097 |
| core-foundation-sys | 0.8.7 | `MIT OR Apache-2.0` | MIT | L0097 |
| core-graphics | 0.23.2 | `MIT OR Apache-2.0` | MIT | L0097 |
| core-graphics-types | 0.1.3 | `MIT OR Apache-2.0` | MIT | L0097 |
| core_detect | 1.0.0 | `MIT/Apache-2.0` | MIT | L0103 |
| coreaudio-rs | 0.11.3 | `MIT/Apache-2.0` | MIT | L0104 |
| coreaudio-sys | 0.2.18 | `MIT` | MIT | L0104 |
| cpal | 0.15.3 | `Apache-2.0` | Apache-2.0 | L0003 |
| cpubits | 0.1.1 | `MIT OR Apache-2.0` | MIT | L0105 |
| cpufeatures | 0.2.17 | `MIT OR Apache-2.0` | MIT | L0106 |
| cpufeatures | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0092 |
| crc | 3.4.0 | `MIT OR Apache-2.0` | MIT | L0107 |
| crc-catalog | 2.5.0 | `MIT OR Apache-2.0` | MIT | L0108 |
| crc32fast | 1.5.0 | `MIT OR Apache-2.0` | MIT | L0109 |
| crossbeam-channel | 0.5.16 | `MIT OR Apache-2.0` | MIT | L0110, L0021 |
| crossbeam-utils | 0.8.22 | `MIT OR Apache-2.0` | MIT | L0110 |
| crunchy | 0.2.4 | `MIT` | MIT | L0111 |
| crypto-bigint | 0.7.12 | `Apache-2.0 OR MIT` | MIT | L0063 |
| crypto-common | 0.1.7 | `MIT OR Apache-2.0` | MIT | L0112 |
| crypto-common | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0113 |
| crypto-primes | 0.7.2 | `Apache-2.0 OR MIT` | MIT | L0114 |
| ctr | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0090 |
| ctutils | 0.4.9 | `Apache-2.0 OR MIT` | MIT | L0115 |
| cursor-icon | 1.2.0 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0116 |
| curve25519-dalek | 5.1.0 | `BSD-3-Clause` | BSD-3-Clause | L0031 |
| curve25519-dalek-derive | 0.1.1 | `MIT/Apache-2.0` | MIT | L0050 |
| dashmap | 6.2.1 | `MIT` | MIT | L0117 |
| dasp_sample | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0118 |
| data-encoding | 2.11.1 | `MIT` | MIT | L0119 |
| data-url | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0120 |
| dbl | 0.5.0 | `MIT OR Apache-2.0` | MIT | L0079 |
| delegate | 0.13.5 | `MIT OR Apache-2.0` | MIT | L0121 |
| der | 0.8.3 | `Apache-2.0 OR MIT` | MIT | L0092 |
| deranged | 0.5.8 | `MIT OR Apache-2.0` | MIT | L0122 |
| derive_arbitrary | 1.4.2 | `MIT OR Apache-2.0` | MIT | L0061 |
| des | 0.9.0 | `MIT OR Apache-2.0` | MIT | L0123 |
| digest | 0.10.7 | `MIT OR Apache-2.0` | MIT | L0099 |
| digest | 0.11.3 | `MIT OR Apache-2.0` | MIT | L0124 |
| dispatch | 0.2.0 | `MIT` | MIT | L0125 |
| dispatch2 | 0.3.1 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0126 |
| displaydoc | 0.2.7 | `MIT OR Apache-2.0` | MIT | L0050 |
| dlib | 0.5.3 | `MIT` | MIT | L0127 |
| document-features | 0.2.12 | `MIT OR Apache-2.0` | MIT | L0128 |
| downcast-rs | 1.2.1 | `MIT/Apache-2.0` | MIT | L0129 |
| dpi | 0.1.2 | `Apache-2.0 AND MIT` | MIT, Apache-2.0 | L0004, L0130 |
| dunce | 1.0.5 | `CC0-1.0 OR MIT-0 OR Apache-2.0` | Apache-2.0 | L0005 |
| ecdsa | 0.17.1 | `Apache-2.0 OR MIT` | MIT | L0131 |
| ecolor | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0132 |
| ed25519 | 3.0.0 | `Apache-2.0 OR MIT` | MIT | L0131 |
| ed25519-dalek | 3.0.0 | `BSD-3-Clause` | BSD-3-Clause | L0032 |
| eframe | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0133 |
| egui | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0133 |
| egui-wgpu | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0134 |
| egui-winit | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0133 |
| egui_glow | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0133 |
| either | 1.19.0 | `MIT OR Apache-2.0` | MIT | L0104 |
| elliptic-curve | 0.14.3 | `Apache-2.0 OR MIT` | MIT | L0135 |
| emath | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0133 |
| encoding_rs | 0.8.44 | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | MIT, BSD-3-Clause | L0136, L0033 |
| endi | 1.1.1 | `MIT` | MIT | L0050 |
| enum_dispatch | 0.3.13 | `MIT OR Apache-2.0` | MIT | L0137 |
| enumflags2 | 0.7.12 | `MIT OR Apache-2.0` | MIT | L0138 |
| enumflags2_derive | 0.7.12 | `MIT OR Apache-2.0` | MIT | L0139 |
| epaint | 0.38.0 | `MIT OR Apache-2.0` | MIT | L0133 |
| epaint_default_fonts | 0.38.0 | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | MIT, OFL-1.1, Ubuntu-font-1.0 | L0045, L0141, L0140, L0333, L0335 |
| equivalent | 1.0.2 | `Apache-2.0 OR MIT` | MIT | L0142 |
| errno | 0.3.14 | `MIT OR Apache-2.0` | MIT | L0143 |
| error-code | 3.4.0 | `BSL-1.0` | BSL-1.0 | L0038 |
| euclid | 0.22.14 | `MIT OR Apache-2.0` | MIT | L0097 |
| event-listener | 5.4.2 | `Apache-2.0 OR MIT` | MIT | L0050 |
| event-listener-strategy | 0.5.4 | `Apache-2.0 OR MIT` | MIT | L0050 |
| fallible-iterator | 0.3.0 | `MIT/Apache-2.0` | MIT | L0144 |
| fallible-streaming-iterator | 0.1.9 | `MIT/Apache-2.0` | MIT | L0145 |
| fastrand | 2.5.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| fax | 0.2.7 | `MIT` | MIT | L0146 |
| fdeflate | 0.3.7 | `MIT OR Apache-2.0` | MIT | L0147 |
| fearless_simd | 1.3.0 | `Apache-2.0 OR MIT` | MIT | L0148 |
| fearless_simd_macros | 0.1.0 | `Apache-2.0 OR MIT` | MIT | L0149 |
| ff | 0.14.0 | `MIT/Apache-2.0` | MIT | L0150 |
| fiat-crypto | 0.3.0 | `MIT OR Apache-2.0 OR BSD-1-Clause` | MIT | L0151 |
| filetime | 0.2.29 | `MIT/Apache-2.0` | MIT | L0091 |
| filetime_creation | 0.2.0 | `MIT/Apache-2.0` | MIT | L0091 |
| find-msvc-tools | 0.1.11 | `MIT OR Apache-2.0` | MIT | L0091 |
| fixedbitset | 0.5.9 | `MIT OR Apache-2.0` | MIT | L0152 |
| flate2 | 1.1.9 | `MIT OR Apache-2.0` | MIT | L0153 |
| float-cmp | 0.9.0 | `MIT` | MIT | L0154 |
| foldhash | 0.1.5 | `Zlib` | Zlib | L0339 |
| foldhash | 0.2.0 | `Zlib` | Zlib | L0339 |
| font-types | 0.12.7 | `MIT OR Apache-2.0` | MIT | L0155 |
| foreign-types | 0.5.0 | `MIT/Apache-2.0` | MIT | L0156 |
| foreign-types-macros | 0.2.4 | `MIT/Apache-2.0` | MIT | L0156 |
| foreign-types-shared | 0.3.1 | `MIT/Apache-2.0` | MIT | L0156 |
| form_urlencoded | 1.2.3 | `MIT OR Apache-2.0` | MIT | L0157 |
| futures | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| futures-channel | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| futures-core | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| futures-executor | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| futures-io | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| futures-lite | 2.6.1 | `Apache-2.0 OR MIT` | MIT | L0050, L0022 |
| futures-macro | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| futures-sink | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| futures-task | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| futures-util | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0158 |
| generic-array | 0.14.7 | `MIT` | MIT | L0159 |
| gethostname | 1.1.0 | `Apache-2.0` | Apache-2.0 | L0006 |
| getrandom | 0.2.17 | `MIT OR Apache-2.0` | MIT | L0160 |
| getrandom | 0.3.4 | `MIT OR Apache-2.0` | MIT | L0161 |
| getrandom | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0162 |
| ghash | 0.6.0 | `Apache-2.0 OR MIT` | MIT | L0053 |
| gif | 0.14.2 | `MIT OR Apache-2.0` | MIT | L0163 |
| gl_generator | 0.14.0 | `Apache-2.0` | Apache-2.0 | L0007 |
| glifo | 0.5.0 | `Apache-2.0 OR MIT` | MIT | L0164 |
| glob | 0.3.4 | `MIT OR Apache-2.0` | MIT | L0076 |
| gloo-timers | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0165 |
| glow | 0.17.0 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0050 |
| glutin | 0.32.3 | `Apache-2.0` | Apache-2.0 | L0008 |
| glutin-winit | 0.5.0 | `MIT` | MIT | L0166 |
| glutin_egl_sys | 0.7.1 | `Apache-2.0` | Apache-2.0 | L0008 |
| glutin_glx_sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0008 |
| glutin_wgl_sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0008 |
| group | 0.14.0 | `MIT/Apache-2.0` | MIT | L0050 |
| guillotiere | 0.7.0 | `MIT/Apache-2.0` | MIT | L0167 |
| half | 2.7.1 | `MIT OR Apache-2.0` | MIT | L0058 |
| harfrust | 0.15.0 | `MIT` | MIT | L0168 |
| hashbrown | 0.14.5 | `MIT OR Apache-2.0` | MIT | L0169 |
| hashbrown | 0.15.5 | `MIT OR Apache-2.0` | MIT | L0169 |
| hashbrown | 0.17.1 | `MIT OR Apache-2.0` | MIT | L0169 |
| hashlink | 0.9.1 | `MIT OR Apache-2.0` | MIT | L0170 |
| hermit-abi | 0.5.2 | `MIT OR Apache-2.0` | MIT | L0050 |
| hex | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0171 |
| hex-literal | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0172 |
| hkdf | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0173 |
| hmac | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0099 |
| http | 1.6.0 | `MIT OR Apache-2.0` | MIT | L0174 |
| http-body | 1.1.0 | `MIT` | MIT | L0175 |
| http-body-util | 0.1.5 | `MIT` | MIT | L0175 |
| httparse | 1.10.1 | `MIT OR Apache-2.0` | MIT | L0176 |
| httpdate | 1.0.4 | `MIT OR Apache-2.0` | MIT | L0177 |
| hybrid-array | 0.4.16 | `MIT OR Apache-2.0` | MIT | L0100 |
| hyper | 1.13.1 | `MIT` | MIT | L0178 |
| hyper-rustls | 0.27.11 | `Apache-2.0 OR ISC OR MIT` | MIT | L0179 |
| hyper-util | 0.1.22 | `MIT` | MIT | L0180 |
| icu_collections | 2.3.0 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| icu_locale_core | 2.3.0 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| icu_normalizer | 2.3.0 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| icu_normalizer_data | 2.3.0 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| icu_properties | 2.3.0 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| icu_properties_data | 2.3.0 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| icu_provider | 2.3.1 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| idna | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0120 |
| idna_adapter | 1.2.2 | `Apache-2.0 OR MIT` | MIT | L0181 |
| image | 0.25.10 | `MIT OR Apache-2.0` | MIT | L0147 |
| image-webp | 0.2.4 | `MIT OR Apache-2.0` | MIT | L0147 |
| imagesize | 0.15.0 | `MIT` | MIT | L0182 |
| indexmap | 2.14.0 | `Apache-2.0 OR MIT` | MIT | L0183 |
| inout | 0.2.6 | `MIT OR Apache-2.0` | MIT | L0184 |
| ipnet | 2.12.3 | `MIT OR Apache-2.0` | MIT | L0185 |
| itertools | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0104 |
| itertools | 0.15.0 | `MIT OR Apache-2.0` | MIT | L0104 |
| itoa | 1.0.19 | `MIT OR Apache-2.0` | MIT | L0050 |
| jiff | 1.1.1 | `Unlicense OR MIT` | MIT | L0044, L0055 |
| jiff-core | 1.1.1 | `Unlicense OR MIT` | MIT | L0044, L0055 |
| jiff-static | 1.1.1 | `Unlicense OR MIT` | MIT | L0044, L0055 |
| jni | 0.21.1 | `MIT/Apache-2.0` | MIT | L0186 |
| jni | 0.22.4 | `MIT OR Apache-2.0` | MIT | L0187 |
| jni-macros | 0.22.4 | `MIT OR Apache-2.0` | MIT | L0188 |
| jni-sys | 0.3.1 | `MIT OR Apache-2.0` | MIT | L0189 |
| jni-sys | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0189 |
| jni-sys-macros | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0190 |
| jobserver | 0.1.35 | `MIT OR Apache-2.0` | MIT | L0091 |
| js-sys | 0.3.107 | `MIT OR Apache-2.0` | MIT | L0091 |
| kamadak-exif | 0.6.2 | `BSD-2-Clause` | BSD-2-Clause | L0028 |
| keccak | 0.2.4 | `Apache-2.0 OR MIT` | MIT | L0191 |
| keyring | 4.2.0 | `MIT OR Apache-2.0` | MIT | L0060 |
| keyring-core | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0060 |
| khronos_api | 3.1.0 | `Apache-2.0` | Apache-2.0 | L0009 |
| kurbo | 0.13.1 | `Apache-2.0 OR MIT` | MIT | L0148 |
| libbz2-rs-sys | 0.2.8 | `bzip2-1.0.6` | bzip2-1.0.6 | L0036 |
| libc | 0.2.189 | `MIT OR Apache-2.0` | MIT | L0192 |
| libloading | 0.8.9 | `ISC` | ISC | L0040 |
| libm | 0.2.16 | `MIT` | MIT | L0024 |
| libredox | 0.1.20 | `MIT` | MIT | L0193 |
| libsqlite3-sys | 0.28.0 | `MIT` | MIT | L0194 |
| linebender_resource_handle | 0.1.1 | `Apache-2.0 OR MIT` | MIT | L0058 |
| linux-raw-sys | 0.12.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0050 |
| linux-raw-sys | 0.4.15 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0050 |
| litemap | 0.8.3 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| litrs | 1.0.0 | `MIT OR Apache-2.0` | MIT | L0195 |
| lock_api | 0.4.14 | `MIT OR Apache-2.0` | MIT | L0196 |
| log | 0.4.35 | `MIT OR Apache-2.0` | MIT | L0076 |
| lru-slab | 0.1.3 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0197 |
| lz4rip | 0.12.20 | `MIT` | MIT | L0198 |
| lz4rip-core | 0.7.2 | `MIT` | MIT | L0198 |
| lz4rip-decode | 0.11.8 | `MIT` | MIT | L0198 |
| lz4rip-encode | 0.10.27 | `MIT` | MIT | L0198 |
| lzma-rust | 0.1.7 | `Apache-2.0` | Apache-2.0 | L0010 |
| lzma-rust2 | 0.26.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| mach2 | 0.4.3 | `BSD-2-Clause OR MIT OR Apache-2.0` | MIT | L0199 |
| md-5 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0200 |
| md4 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0201 |
| md5 | 0.8.1 | `Apache-2.0 OR MIT` | MIT | L0025 |
| memchr | 2.8.3 | `Unlicense OR MIT` | MIT | L0044, L0055 |
| memmap2 | 0.9.11 | `MIT OR Apache-2.0` | MIT | L0202 |
| memoffset | 0.9.1 | `MIT` | MIT | L0203 |
| minimal-lexical | 0.2.1 | `MIT/Apache-2.0` | MIT | L0050 |
| miniz_oxide | 0.8.9 | `MIT OR Zlib OR Apache-2.0` | MIT | L0204, L0205 |
| mio | 1.2.4 | `MIT` | MIT | L0206 |
| ml-dsa | 0.1.3 | `Apache-2.0 OR MIT` | MIT | L0207 |
| module-lattice | 0.2.7 | `Apache-2.0 OR MIT` | MIT | L0208 |
| moxcms | 0.8.1 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 | L0011 |
| multiversion_no_op | 1.0.0 | `Apache-2.0 OR MIT` | MIT | L0136 |
| mutate_once | 0.1.2 | `BSD-2-Clause` | BSD-2-Clause | L0029 |
| naga | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0209 |
| naga-types | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0209 |
| ndk | 0.8.0 | `MIT OR Apache-2.0` | MIT | L0210 |
| ndk | 0.9.0 | `MIT OR Apache-2.0` | MIT | L0210 |
| ndk-context | 0.1.1 | `MIT OR Apache-2.0` | MIT | L0211 |
| ndk-sys | 0.5.0+25.2.9519653 | `MIT OR Apache-2.0` | MIT | L0211 |
| ndk-sys | 0.6.0+11769913 | `MIT OR Apache-2.0` | MIT | L0211 |
| nix | 0.31.4 | `MIT` | MIT | L0212 |
| nohash-hasher | 0.2.0 | `Apache-2.0 OR MIT` | MIT | L0213 |
| nom | 7.1.3 | `MIT` | MIT | L0214 |
| nom | 8.0.0 | `MIT` | MIT | L0214 |
| normpath | 1.5.2 | `MIT OR Apache-2.0` | MIT | L0215, L0026 |
| nt-time | 0.8.1 | `Apache-2.0 OR MIT` | MIT | L0216 |
| num | 0.4.3 | `MIT OR Apache-2.0` | MIT | L0076 |
| num-bigint | 0.4.8 | `MIT OR Apache-2.0` | MIT | L0076 |
| num-bigint | 0.5.1 | `MIT OR Apache-2.0` | MIT | L0076 |
| num-complex | 0.4.6 | `MIT OR Apache-2.0` | MIT | L0076 |
| num-conv | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0217 |
| num-derive | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0076 |
| num-integer | 0.1.47 | `MIT OR Apache-2.0` | MIT | L0076 |
| num-iter | 0.1.46 | `MIT OR Apache-2.0` | MIT | L0076 |
| num-rational | 0.4.2 | `MIT OR Apache-2.0` | MIT | L0076 |
| num-traits | 0.2.19 | `MIT OR Apache-2.0` | MIT | L0076 |
| num_enum | 0.7.6 | `BSD-3-Clause OR MIT OR Apache-2.0` | MIT | L0050 |
| num_enum_derive | 0.7.6 | `BSD-3-Clause OR MIT OR Apache-2.0` | MIT | L0050 |
| objc-sys | 0.3.5 | `MIT` | MIT | L0081 |
| objc2 | 0.5.2 | `MIT` | MIT | L0080 |
| objc2 | 0.6.5 | `MIT` | MIT | L0081 |
| objc2-app-kit | 0.2.2 | `MIT` | MIT | L0218 |
| objc2-app-kit | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0218 |
| objc2-cloud-kit | 0.2.2 | `MIT` | MIT | L0219 |
| objc2-contacts | 0.2.2 | `MIT` | MIT | L0220 |
| objc2-core-data | 0.2.2 | `MIT` | MIT | L0221 |
| objc2-core-foundation | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0222 |
| objc2-core-graphics | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0223 |
| objc2-core-image | 0.2.2 | `MIT` | MIT | L0224 |
| objc2-core-location | 0.2.2 | `MIT` | MIT | L0225 |
| objc2-encode | 4.1.0 | `MIT` | MIT | L0081 |
| objc2-foundation | 0.2.2 | `MIT` | MIT | L0226 |
| objc2-foundation | 0.3.2 | `MIT` | MIT | L0226 |
| objc2-io-surface | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0227 |
| objc2-link-presentation | 0.2.2 | `MIT` | MIT | L0228 |
| objc2-metal | 0.2.2 | `MIT` | MIT | L0229 |
| objc2-quartz-core | 0.2.2 | `MIT` | MIT | L0230 |
| objc2-symbols | 0.2.2 | `MIT` | MIT | L0231 |
| objc2-ui-kit | 0.2.2 | `MIT` | MIT | L0232 |
| objc2-ui-kit | 0.3.2 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0232 |
| objc2-uniform-type-identifiers | 0.2.2 | `MIT` | MIT | L0233 |
| objc2-user-notifications | 0.2.2 | `MIT` | MIT | L0234 |
| oboe | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0012 |
| oboe-sys | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0012 |
| once_cell | 1.21.4 | `MIT OR Apache-2.0` | MIT | L0050 |
| opener | 0.8.5 | `MIT OR Apache-2.0` | MIT | L0058, L0235 |
| orbclient | 0.3.55 | `MIT` | MIT | L0236 |
| ordered-stream | 0.2.0 | `MIT OR Apache-2.0` | MIT | L0050 |
| os_pipe | 1.2.4 | `MIT` | MIT | L0237 |
| owned_ttf_parser | 0.25.1 | `Apache-2.0` | Apache-2.0 | L0001 |
| p256 | 0.14.0 | `Apache-2.0 OR MIT` | MIT | L0135 |
| p384 | 0.14.0 | `Apache-2.0 OR MIT` | MIT | L0238 |
| p521 | 0.14.1 | `Apache-2.0 OR MIT` | MIT | L0135 |
| pageant | 0.2.5 | `Apache-2.0` | Apache-2.0 | L0013 |
| parking | 2.2.1 | `Apache-2.0 OR MIT` | MIT | L0050, L0014 |
| parking_lot | 0.12.5 | `MIT OR Apache-2.0` | MIT | L0196 |
| parking_lot_core | 0.9.12 | `MIT OR Apache-2.0` | MIT | L0196 |
| password-hash | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0135 |
| pbkdf2 | 0.13.0 | `MIT OR Apache-2.0` | MIT | L0239 |
| pem-rfc7468 | 1.0.0 | `Apache-2.0 OR MIT` | MIT | L0240 |
| peniko | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0148 |
| percent-encoding | 2.3.2 | `MIT OR Apache-2.0` | MIT | L0120 |
| petgraph | 0.8.3 | `MIT OR Apache-2.0` | MIT | L0046, L0104 |
| phc | 0.6.1 | `Apache-2.0 OR MIT` | MIT | L0063 |
| phf | 0.14.0 | `MIT` | MIT | L0241 |
| phf_generator | 0.14.0 | `MIT` | MIT | L0241 |
| phf_macros | 0.14.0 | `MIT` | MIT | L0241 |
| phf_shared | 0.14.0 | `MIT` | MIT | L0241 |
| pico-args | 0.5.0 | `MIT` | MIT | L0242 |
| pin-project | 1.1.13 | `Apache-2.0 OR MIT` | MIT | L0050 |
| pin-project-internal | 1.1.13 | `Apache-2.0 OR MIT` | MIT | L0050 |
| pin-project-lite | 0.2.17 | `Apache-2.0 OR MIT` | MIT | L0050 |
| piper | 0.2.5 | `MIT OR Apache-2.0` | MIT | L0050 |
| pkcs1 | 0.8.0 | `Apache-2.0 OR MIT` | MIT | L0063 |
| pkcs5 | 0.8.1 | `Apache-2.0 OR MIT` | MIT | L0063 |
| pkcs8 | 0.11.0 | `Apache-2.0 OR MIT` | MIT | L0092 |
| pkg-config | 0.3.34 | `MIT OR Apache-2.0` | MIT | L0091 |
| plain | 0.2.3 | `MIT/Apache-2.0` | MIT | L0243 |
| png | 0.18.1 | `MIT OR Apache-2.0` | MIT | L0244 |
| polling | 3.11.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| poly1305 | 0.9.1 | `Apache-2.0 OR MIT` | MIT | L0245 |
| polycool | 0.4.0 | `MIT OR Apache-2.0` | MIT | L0148 |
| polyval | 0.7.3 | `Apache-2.0 OR MIT` | MIT | L0053 |
| portable-atomic | 1.15.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| portable-atomic-util | 0.2.8 | `Apache-2.0 OR MIT` | MIT | L0050 |
| potential_utf | 0.1.6 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| powerfmt | 0.2.0 | `MIT OR Apache-2.0` | MIT | L0246 |
| primefield | 0.14.0 | `Apache-2.0 OR MIT` | MIT | L0207 |
| primeorder | 0.14.0 | `Apache-2.0 OR MIT` | MIT | L0247 |
| proc-macro-crate | 3.5.0 | `MIT OR Apache-2.0` | MIT | L0050 |
| proc-macro2 | 1.0.107 | `MIT OR Apache-2.0` | MIT | L0050 |
| profiling | 1.0.18 | `MIT OR Apache-2.0` | MIT | L0248 |
| pxfm | 0.1.30 | `BSD-3-Clause OR Apache-2.0` | Apache-2.0 | L0011 |
| quick-error | 2.0.1 | `MIT/Apache-2.0` | MIT | L0249 |
| quick-xml | 0.41.0 | `MIT` | MIT | L0250 |
| quinn | 0.11.12 | `MIT OR Apache-2.0` | MIT | L0251 |
| quinn-proto | 0.11.19 | `MIT OR Apache-2.0` | MIT | L0251 |
| quinn-udp | 0.5.16 | `MIT OR Apache-2.0` | MIT | L0251 |
| quote | 1.0.47 | `MIT OR Apache-2.0` | MIT | L0050 |
| r-efi | 5.3.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | MIT | L0252 |
| r-efi | 6.0.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | MIT | L0252 |
| rand | 0.10.5 | `MIT OR Apache-2.0` | MIT | L0253 |
| rand_core | 0.10.1 | `MIT OR Apache-2.0` | MIT | L0254 |
| rand_pcg | 0.10.3 | `MIT OR Apache-2.0` | MIT | L0255 |
| raw-window-handle | 0.6.2 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0256 |
| read-fonts | 0.46.0 | `MIT OR Apache-2.0` | MIT | L0155 |
| redox_syscall | 0.4.1 | `MIT` | MIT | L0257 |
| redox_syscall | 0.5.18 | `MIT` | MIT | L0257 |
| redox_syscall | 0.9.2 | `MIT` | MIT | L0257 |
| regex | 1.13.2 | `MIT OR Apache-2.0` | MIT | L0076 |
| regex-automata | 0.4.19 | `MIT OR Apache-2.0` | MIT | L0076 |
| regex-syntax | 0.8.12 | `MIT OR Apache-2.0` | MIT | L0076 |
| renderdoc-sys | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0258 |
| reqwest | 0.12.28 | `MIT OR Apache-2.0` | MIT | L0259 |
| resvg | 0.50.0 | `Apache-2.0 OR MIT` | MIT | L0260 |
| rfc6979 | 0.6.0 | `Apache-2.0 OR MIT` | MIT | L0131 |
| rgb | 0.8.53 | `MIT` | MIT | L0261 |
| ring | 0.17.14 | `Apache-2.0 AND ISC` | Apache-2.0, ISC | L0047, L0020, L0041, L0015 |
| roxmltree | 0.21.3 | `MIT OR Apache-2.0` | MIT | L0262 |
| rsa | 0.10.0 | `MIT OR Apache-2.0` | MIT | L0050 |
| rusqlite | 0.31.0 | `MIT` | MIT | L0194 |
| russh | 0.66.2 | `Apache-2.0` | Apache-2.0 | L0016 |
| russh-cryptovec | 0.66.2 | `Apache-2.0` | Apache-2.0 | L0017 |
| russh-sftp | 4.0.0 | `Apache-2.0` | Apache-2.0 | L0003 |
| russh-util | 0.66.0 | `Apache-2.0` | Apache-2.0 | L0018 |
| rustc-hash | 1.1.0 | `Apache-2.0/MIT` | MIT | L0050 |
| rustc-hash | 2.1.3 | `Apache-2.0 OR MIT` | MIT | L0050 |
| rustc_version | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0196 |
| rustix | 0.38.44 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0050 |
| rustix | 1.1.4 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0050 |
| rustls | 0.23.49 | `Apache-2.0 OR ISC OR MIT` | MIT | L0179 |
| rustls-pki-types | 1.16.0 | `MIT OR Apache-2.0` | MIT | L0263 |
| rustls-webpki | 0.103.17 | `ISC` | ISC | L0042 |
| rustversion | 1.0.23 | `MIT OR Apache-2.0` | MIT | L0050 |
| ryu | 1.0.23 | `Apache-2.0 OR BSL-1.0` | Apache-2.0 | L0019 |
| salsa20 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0264 |
| same-file | 1.0.6 | `Unlicense/MIT` | MIT | L0044, L0265 |
| scoped-tls | 1.0.1 | `MIT/Apache-2.0` | MIT | L0091 |
| scopeguard | 1.2.0 | `MIT OR Apache-2.0` | MIT | L0266 |
| scrypt | 0.12.0 | `MIT OR Apache-2.0` | MIT | L0063 |
| sec1 | 0.8.1 | `Apache-2.0 OR MIT` | MIT | L0063 |
| secret-service | 5.2.0 | `MIT OR Apache-2.0` | MIT | L0267 |
| security-framework | 3.7.0 | `MIT OR Apache-2.0` | MIT | L0268 |
| security-framework-sys | 2.17.0 | `MIT OR Apache-2.0` | MIT | L0268 |
| self_cell | 1.3.0 | `Apache-2.0 OR GPL-2.0-only` | Apache-2.0 | L0003 |
| semver | 1.0.28 | `MIT OR Apache-2.0` | MIT | L0050 |
| send_wrapper | 0.6.0 | `MIT/Apache-2.0` | MIT | L0050 |
| serde | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0050 |
| serde_bytes | 0.11.19 | `MIT OR Apache-2.0` | MIT | L0050 |
| serde_core | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0050 |
| serde_derive | 1.0.229 | `MIT OR Apache-2.0` | MIT | L0050 |
| serde_json | 1.0.157 | `MIT OR Apache-2.0` | MIT | L0050 |
| serde_repr | 0.1.21 | `MIT OR Apache-2.0` | MIT | L0050 |
| serde_spanned | 1.1.3 | `MIT OR Apache-2.0` | MIT | L0269 |
| serde_urlencoded | 0.7.1 | `MIT/Apache-2.0` | MIT | L0270 |
| serdect | 0.4.3 | `Apache-2.0 OR MIT` | MIT | L0271 |
| sevenz-rust | 0.6.1 | `Apache-2.0` | Apache-2.0 | L0003 |
| sha1 | 0.11.0 | `MIT OR Apache-2.0` | MIT | L0200 |
| sha2 | 0.10.9 | `MIT OR Apache-2.0` | MIT | L0272 |
| sha2 | 0.11.3 | `MIT OR Apache-2.0` | MIT | L0200 |
| shake | 0.1.0 | `MIT OR Apache-2.0` | MIT | L0273 |
| shlex | 1.3.0 | `MIT OR Apache-2.0` | MIT | L0274 |
| shlex | 2.0.1 | `MIT OR Apache-2.0` | MIT | L0274 |
| signal-hook-registry | 1.4.8 | `MIT OR Apache-2.0` | MIT | L0275 |
| signature | 3.0.0 | `Apache-2.0 OR MIT` | MIT | L0131 |
| simd-adler32 | 0.3.10 | `MIT` | MIT | L0276 |
| simd_cesu8 | 1.2.0 | `Apache-2.0 OR MIT` | MIT | L0050 |
| simdutf8 | 0.1.5 | `MIT OR Apache-2.0` | MIT | L0058 |
| simplecss | 0.2.2 | `Apache-2.0 OR MIT` | MIT | L0277 |
| siphasher | 1.0.3 | `MIT/Apache-2.0` | MIT | L0278 |
| skrifa | 0.49.0 | `MIT OR Apache-2.0` | MIT | L0155 |
| slab | 0.4.12 | `MIT` | MIT | L0279 |
| slotmap | 1.1.1 | `Zlib` | Zlib | L0340 |
| smallvec | 1.16.6 | `MIT OR Apache-2.0` | MIT | L0280 |
| smb2 | 0.44.0 | `MIT OR Apache-2.0` | MIT | L0281 |
| smithay-client-toolkit | 0.19.2 | `MIT` | MIT | L0088 |
| smithay-client-toolkit | 0.20.0 | `MIT` | MIT | L0088 |
| smithay-clipboard | 0.7.3 | `MIT` | MIT | L0282 |
| smol_str | 0.2.2 | `MIT OR Apache-2.0` | MIT | L0050 |
| socket2 | 0.6.5 | `MIT OR Apache-2.0` | MIT | L0091 |
| spki | 0.8.1 | `Apache-2.0 OR MIT` | MIT | L0063 |
| sponge-cursor | 0.1.0 | `MIT OR Apache-2.0` | MIT | L0273 |
| ssh-cipher | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0105 |
| ssh-derive | 0.4.2 | `Apache-2.0 OR MIT` | MIT | L0283 |
| ssh-encoding | 0.4.2 | `Apache-2.0 OR MIT` | MIT | L0063 |
| ssh-key | 0.7.0 | `Apache-2.0 OR MIT` | MIT | L0063 |
| stable_deref_trait | 1.2.1 | `MIT OR Apache-2.0` | MIT | L0284 |
| static_assertions | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0285 |
| strict-num | 0.1.1 | `MIT` | MIT | L0286 |
| subtle | 2.6.1 | `BSD-3-Clause` | BSD-3-Clause | L0034 |
| svgtypes | 0.16.2 | `Apache-2.0 OR MIT` | MIT | L0287 |
| syn | 2.0.119 | `MIT OR Apache-2.0` | MIT | L0050 |
| syn | 3.0.10 | `MIT OR Apache-2.0` | MIT | L0050 |
| sync_wrapper | 1.0.3 | `Apache-2.0` | Apache-2.0 | L0001 |
| synstructure | 0.13.2 | `MIT` | MIT | L0288 |
| tar | 0.4.47 | `MIT OR Apache-2.0` | MIT | L0289 |
| tempfile | 3.27.0 | `MIT OR Apache-2.0` | MIT | L0290 |
| thiserror | 1.0.69 | `MIT OR Apache-2.0` | MIT | L0050 |
| thiserror | 2.0.21 | `MIT OR Apache-2.0` | MIT | L0050 |
| thiserror-impl | 1.0.69 | `MIT OR Apache-2.0` | MIT | L0050 |
| thiserror-impl | 2.0.21 | `MIT OR Apache-2.0` | MIT | L0050 |
| tiff | 0.11.3 | `MIT` | MIT | L0291 |
| time | 0.3.55 | `MIT OR Apache-2.0` | MIT | L0292 |
| time-core | 0.1.9 | `MIT OR Apache-2.0` | MIT | L0292 |
| time-macros | 0.2.32 | `MIT OR Apache-2.0` | MIT | L0292 |
| tiny-skia | 0.12.0 | `BSD-3-Clause` | BSD-3-Clause | L0035 |
| tiny-skia-path | 0.12.0 | `BSD-3-Clause` | BSD-3-Clause | L0035 |
| tinystr | 0.8.4 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| tinyvec | 1.13.3 | `Zlib OR Apache-2.0 OR MIT` | MIT | L0293 |
| tokio | 1.54.2 | `MIT` | MIT | L0294 |
| tokio-macros | 2.7.2 | `MIT` | MIT | L0295 |
| tokio-rustls | 0.26.6 | `MIT OR Apache-2.0` | MIT | L0296 |
| tokio-util | 0.7.20 | `MIT` | MIT | L0294 |
| toml | 1.2.3+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0269 |
| toml_datetime | 1.1.3+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0269 |
| toml_edit | 0.25.13+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0269 |
| toml_parser | 1.1.7+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0269 |
| toml_writer | 1.2.0+spec-1.1.0 | `MIT OR Apache-2.0` | MIT | L0269 |
| tower | 0.5.3 | `MIT` | MIT | L0297 |
| tower-http | 0.6.11 | `MIT` | MIT | L0298 |
| tower-layer | 0.3.3 | `MIT` | MIT | L0297 |
| tower-service | 0.3.3 | `MIT` | MIT | L0297 |
| tracing | 0.1.44 | `MIT` | MIT | L0299 |
| tracing-attributes | 0.1.31 | `MIT` | MIT | L0299 |
| tracing-core | 0.1.36 | `MIT` | MIT | L0299 |
| trash | 5.4.2 | `MIT` | MIT | L0300 |
| tree_magic_mini | 3.2.2 | `MIT` | MIT | L0301 |
| try-lock | 0.2.5 | `MIT` | MIT | L0302 |
| ttf-parser | 0.25.1 | `MIT OR Apache-2.0` | MIT | L0287 |
| type-map | 0.5.1 | `MIT/Apache-2.0` | MIT | L0303 |
| typenum | 1.20.1 | `MIT OR Apache-2.0` | MIT | L0048, L0304 |
| uds_windows | 1.2.1 | `MIT` | MIT | L0305 |
| unicode-general-category | 1.1.0 | `Apache-2.0` | Apache-2.0 | L0004 |
| unicode-ident | 1.0.24 | `(MIT OR Apache-2.0) AND Unicode-3.0` | MIT, Unicode-3.0 | L0050, L0337 |
| unicode-properties | 0.1.5 | `(MIT OR Apache-2.0) AND Unicode-3.0` | MIT, Unicode-3.0 | L0306, L0338 |
| unicode-segmentation | 1.13.3 | `MIT OR Apache-2.0` | MIT | L0306 |
| unicode-width | 0.1.14 | `MIT OR Apache-2.0` | MIT | L0306 |
| universal-hash | 0.6.1 | `MIT OR Apache-2.0` | MIT | L0307 |
| untrusted | 0.9.0 | `ISC` | ISC | L0043 |
| url | 2.5.9 | `MIT OR Apache-2.0` | MIT | L0120 |
| urlencoding | 2.1.3 | `MIT` | MIT | L0308 |
| usvg | 0.50.0 | `Apache-2.0 OR MIT` | MIT | L0260 |
| utf8_iter | 1.1.0 | `Apache-2.0 OR MIT` | MIT | L0136 |
| utf_types | 1.0.0 | `Apache-2.0 OR MIT` | MIT | L0136 |
| uuid | 1.29.3 | `Apache-2.0 OR MIT` | MIT | L0309 |
| vcpkg | 0.2.15 | `MIT/Apache-2.0` | MIT | L0310 |
| vello_common | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0311 |
| vello_cpu | 0.4.0 | `Apache-2.0 OR MIT` | MIT | L0311 |
| version_check | 0.9.5 | `MIT/Apache-2.0` | MIT | L0312 |
| walkdir | 2.5.0 | `Unlicense/MIT` | MIT | L0044, L0055 |
| want | 0.3.2 | `MIT` | MIT | L0313 |
| wasi | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0050 |
| wasip2 | 1.0.4+wasi-0.2.12 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0050 |
| wasm-bindgen | 0.2.130 | `MIT OR Apache-2.0` | MIT | L0091 |
| wasm-bindgen-futures | 0.4.80 | `MIT OR Apache-2.0` | MIT | L0091 |
| wasm-bindgen-macro | 0.2.130 | `MIT OR Apache-2.0` | MIT | L0091 |
| wasm-bindgen-macro-support | 0.2.130 | `MIT OR Apache-2.0` | MIT | L0091 |
| wasm-bindgen-shared | 0.2.130 | `MIT OR Apache-2.0` | MIT | L0091 |
| wayland-backend | 0.3.17 | `MIT` | MIT | L0314 |
| wayland-client | 0.31.15 | `MIT` | MIT | L0314 |
| wayland-csd-frame | 0.3.0 | `MIT` | MIT | L0116 |
| wayland-cursor | 0.31.14 | `MIT` | MIT | L0314 |
| wayland-protocols | 0.32.13 | `MIT` | MIT | L0314, L0315 |
| wayland-protocols-experimental | 20250721.0.1 | `MIT` | MIT | L0314 |
| wayland-protocols-misc | 0.3.12 | `MIT` | MIT | L0314 |
| wayland-protocols-plasma | 0.3.12 | `MIT` | MIT | L0314 |
| wayland-protocols-wlr | 0.3.12 | `MIT` | MIT | L0314 |
| wayland-scanner | 0.31.11 | `MIT` | MIT | L0314 |
| wayland-sys | 0.31.11 | `MIT` | MIT | L0314 |
| web-sys | 0.3.107 | `MIT OR Apache-2.0` | MIT | L0091 |
| web-time | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0316 |
| webpki-roots | 1.0.12 | `CDLA-Permissive-2.0` | CDLA-Permissive-2.0 | L0039 |
| weezl | 0.1.12 | `MIT OR Apache-2.0` | MIT | L0317 |
| wgpu | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0209 |
| wgpu-core | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0209 |
| wgpu-core-deps-windows-linux-android | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0209 |
| wgpu-hal | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0209 |
| wgpu-naga-bridge | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0209 |
| wgpu-types | 30.0.2 | `MIT OR Apache-2.0` | MIT | L0209 |
| winapi-util | 0.1.11 | `Unlicense OR MIT` | MIT | L0044, L0265 |
| windows | 0.54.0 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows | 0.62.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-collections | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-core | 0.54.0 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-core | 0.62.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-future | 0.3.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-implement | 0.60.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-interface | 0.59.3 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-link | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-native-keyring-store | 1.1.0 | `MIT OR Apache-2.0` | MIT | L0060 |
| windows-numerics | 0.3.1 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-result | 0.1.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-result | 0.4.1 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-strings | 0.5.1 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-sys | 0.45.0 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-sys | 0.52.0 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-sys | 0.59.0 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-sys | 0.61.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-targets | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-targets | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows-threading | 0.2.1 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_aarch64_gnullvm | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_aarch64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_aarch64_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_aarch64_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_i686_gnu | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_i686_gnu | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_i686_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_i686_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_i686_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_x86_64_gnu | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_x86_64_gnu | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_x86_64_gnullvm | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_x86_64_gnullvm | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_x86_64_msvc | 0.42.2 | `MIT OR Apache-2.0` | MIT | L0318 |
| windows_x86_64_msvc | 0.52.6 | `MIT OR Apache-2.0` | MIT | L0318 |
| winit | 0.30.13 | `Apache-2.0` | Apache-2.0 | L0004 |
| winnow | 1.0.4 | `MIT` | MIT | L0319 |
| winresource | 0.1.34 | `MIT` | MIT | L0320 |
| wit-bindgen | 0.57.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | MIT | L0050 |
| wl-clipboard-rs | 0.9.5 | `MIT OR Apache-2.0` | MIT | L0321 |
| wnaf | 0.14.1 | `Apache-2.0 OR MIT` | MIT | L0322 |
| writeable | 0.6.4 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| x11-dl | 2.21.0 | `MIT` | MIT | L0050 |
| x11rb | 0.13.2 | `MIT OR Apache-2.0` | MIT | L0323 |
| x11rb-protocol | 0.13.2 | `MIT OR Apache-2.0` | MIT | L0323 |
| xcursor | 0.3.11 | `MIT` | MIT | L0324 |
| xkbcommon-dl | 0.4.2 | `MIT` | MIT | L0325 |
| xkeysym | 0.2.1 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0326 |
| xml-rs | 0.8.29 | `MIT` | MIT | L0327 |
| yoke | 0.8.3 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| yoke-derive | 0.8.2 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| zbus | 5.19.0 | `MIT` | MIT | L0328 |
| zbus-lockstep | 0.5.2 | `MIT` | MIT | L0050 |
| zbus-lockstep-macros | 0.5.2 | `MIT` | MIT | L0050 |
| zbus-secret-service-keyring-store | 1.0.1 | `MIT OR Apache-2.0` | MIT | L0060 |
| zbus_macros | 5.19.0 | `MIT` | MIT | L0328 |
| zbus_names | 4.3.5 | `MIT` | MIT | L0328 |
| zbus_xml | 5.2.1 | `MIT` | MIT | L0328 |
| zcheapstr | 1.4.0 | `MIT` | MIT | L0329 |
| zerocopy | 0.8.56 | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT | L0330 |
| zerocopy-derive | 0.8.56 | `BSD-2-Clause OR Apache-2.0 OR MIT` | MIT | L0330 |
| zerofrom | 0.1.8 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| zerofrom-derive | 0.1.7 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| zeroize | 1.9.0 | `Apache-2.0 OR MIT` | MIT | L0191 |
| zerotrie | 0.2.5 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| zerovec | 0.11.8 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| zerovec-derive | 0.11.7 | `Unicode-3.0` | Unicode-3.0 | L0336 |
| zip | 2.4.2 | `MIT` | MIT | L0331 |
| zmij | 1.0.23 | `MIT` | MIT | L0050 |
| zune-core | 0.5.3 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0332 |
| zune-jpeg | 0.5.15 | `MIT OR Apache-2.0 OR Zlib` | MIT | L0332 |
| zvariant | 5.15.1 | `MIT` | MIT | L0328 |
| zvariant_derive | 5.15.1 | `MIT` | MIT | L0328 |
| zvariant_utils | 4.2.0 | `MIT` | MIT | L0050 |

## Notice files and attributions

The following packages ship additional notice/attribution files (full text in `THIRD_PARTY_LICENSES.txt`):

- **atomic-waker 1.1.2** — L0022
- **cfg_aliases 0.2.2** — L0095
- **crossbeam-channel 0.5.16** — L0021
- **futures-lite 2.6.1** — L0022
- **normpath 1.5.2** — L0026
- **opener 0.8.5** — L0235
- **parking 2.2.1** — L0014

## Text index

| ID | License / notice kind | Used by | Source file |
|---|---|---|---|
| L0001 | Apache-2.0 | ab_glyph 0.2.32, ab_glyph_rasterizer 0.1.10, owned_ttf_parser 0.25.1, sync_wrapper 1.0.3 | LICENSE |
| L0002 | Apache-2.0 | accesskit_winit 0.34.3 | generated fallback (Apache-2.0) |
| L0003 | Apache-2.0 | clang-sys 1.9.1, codespan-reporting 0.13.1, cpal 0.15.3, lzma-rust2 0.26.1, russh-sftp 4.0.0, self_cell 1.3.0, sevenz-rust 0.6.1 | LICENSE, LICENSE-APACHE, LICENSE.txt |
| L0004 | Apache-2.0 | dpi 0.1.2, unicode-general-category 1.1.0, winit 0.30.13 | LICENSE |
| L0005 | Apache-2.0 | dunce 1.0.5 | generated fallback (Apache-2.0) |
| L0006 | Apache-2.0 | gethostname 1.1.0 | LICENSE |
| L0007 | Apache-2.0 | gl_generator 0.14.0 | generated fallback (Apache-2.0) |
| L0008 | Apache-2.0 | glutin 0.32.3, glutin_egl_sys 0.7.1, glutin_glx_sys 0.6.1, glutin_wgl_sys 0.6.1 | LICENSE |
| L0009 | Apache-2.0 | khronos_api 3.1.0 | generated fallback (Apache-2.0) |
| L0010 | Apache-2.0 | lzma-rust 0.1.7 | generated fallback (Apache-2.0) |
| L0011 | Apache-2.0 | moxcms 0.8.1, pxfm 0.1.30 | LICENSE-APACHE.md |
| L0012 | Apache-2.0 | oboe 0.6.1, oboe-sys 0.6.1 | generated fallback (Apache-2.0) |
| L0013 | Apache-2.0 | pageant 0.2.5 | generated fallback (Apache-2.0) |
| L0014 | Apache-2.0 | parking 2.2.1 | LICENSE-THIRD-PARTY |
| L0015 | Apache-2.0 | ring 0.17.14 | LICENSE |
| L0016 | Apache-2.0 | russh 0.66.2 | generated fallback (Apache-2.0) |
| L0017 | Apache-2.0 | russh-cryptovec 0.66.2 | generated fallback (Apache-2.0) |
| L0018 | Apache-2.0 | russh-util 0.66.0 | generated fallback (Apache-2.0) |
| L0019 | Apache-2.0 | ryu 1.0.23 | LICENSE-APACHE |
| L0020 | Apache-2.0, BSD-3-Clause | ring 0.17.14 | LICENSE-BoringSSL |
| L0021 | Apache-2.0, BSD-3-Clause, MIT | crossbeam-channel 0.5.16 | LICENSE-THIRD-PARTY |
| L0022 | Apache-2.0, MIT | atomic-waker 1.1.2, futures-lite 2.6.1 | LICENSE-THIRD-PARTY |
| L0023 | Apache-2.0, MIT | chrono 0.4.45 | LICENSE.txt |
| L0024 | Apache-2.0, MIT | libm 0.2.16 | LICENSE.txt |
| L0025 | Apache-2.0, MIT | md5 0.8.1 | LICENSE.md |
| L0026 | Apache-2.0, MIT | normpath 1.5.2 | LICENSE-THIRD-PARTY |
| L0027 | BSD-2-Clause | arrayref 0.3.9 | LICENSE |
| L0028 | BSD-2-Clause | kamadak-exif 0.6.2 | LICENSE |
| L0029 | BSD-2-Clause | mutate_once 0.1.2 | LICENSE |
| L0030 | BSD-3-Clause | bindgen 0.72.1 | LICENSE |
| L0031 | BSD-3-Clause | curve25519-dalek 5.1.0 | LICENSE |
| L0032 | BSD-3-Clause | ed25519-dalek 3.0.0 | LICENSE |
| L0033 | BSD-3-Clause | encoding_rs 0.8.44 | LICENSE-WHATWG |
| L0034 | BSD-3-Clause | subtle 2.6.1 | LICENSE |
| L0035 | BSD-3-Clause | tiny-skia 0.12.0, tiny-skia-path 0.12.0 | LICENSE |
| L0036 | BSD-3-Clause, Zlib, bzip2-1.0.6 | libbz2-rs-sys 0.2.8 | LICENSE |
| L0037 | BSL-1.0 | clipboard-win 5.4.1 | generated fallback (BSL-1.0) |
| L0038 | BSL-1.0 | error-code 3.4.0 | LICENSE |
| L0039 | CDLA-Permissive-2.0 | webpki-roots 1.0.12 | LICENSE |
| L0040 | ISC | libloading 0.8.9 | LICENSE |
| L0041 | ISC | ring 0.17.14 | LICENSE-other-bits |
| L0042 | ISC | rustls-webpki 0.103.17 | LICENSE |
| L0043 | ISC | untrusted 0.9.0 | LICENSE.txt |
| L0044 | License | aho-corasick 1.1.5, byteorder 1.5.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.3, same-file 1.0.6, walkdir 2.5.0, winapi-util 0.1.11 | COPYING |
| L0045 | License | epaint_default_fonts 0.38.0 | egui-icons.txt |
| L0046 | License | petgraph 0.8.3 | LICENSE.md |
| L0047 | License | ring 0.17.14 | LICENSE |
| L0048 | License | typenum 1.20.1 | LICENSE |
| L0049 | MIT | accesskit 0.25.2, accesskit_atspi_common 0.21.2, accesskit_consumer 0.39.3, accesskit_ios 0.3.0, accesskit_macos 0.27.3, accesskit_unix 0.24.2, accesskit_win… | generated fallback (MIT) |
| L0050 | MIT | adler2 2.0.1, async-channel 2.5.0, async-executor 1.14.0, async-io 2.6.0, async-lock 3.4.2, async-process 2.5.0, async-recursion 1.1.1, async-signal 0.2.14, … | LICENSE, LICENSE-MIT, LICENSE-MIT.txt |
| L0051 | MIT | aead 0.6.1 | LICENSE-MIT |
| L0052 | MIT | aes 0.9.4 | LICENSE-MIT |
| L0053 | MIT | aes-gcm 0.11.1, chacha20 0.10.2, ghash 0.6.0, polyval 0.7.3 | LICENSE-MIT |
| L0054 | MIT | ahash 0.8.12 | LICENSE-MIT |
| L0055 | MIT | aho-corasick 1.1.5, byteorder 1.5.0, byteorder-lite 0.1.0, jiff 1.1.1, jiff-core 1.1.1, jiff-static 1.1.1, memchr 2.8.3, walkdir 2.5.0 | LICENSE-MIT |
| L0056 | MIT | alsa 0.9.1 | LICENSE-MIT |
| L0057 | MIT | alsa-sys 0.3.1 | LICENSE |
| L0058 | MIT | android-activity 0.6.1, color 0.3.3, half 2.7.1, linebender_resource_handle 0.1.1, opener 0.8.5, simdutf8 0.1.5 | LICENSE-MIT |
| L0059 | MIT | android-properties 0.2.2 | LICENSE |
| L0060 | MIT | apple-native-keyring-store 1.0.3, keyring 4.2.0, keyring-core 1.1.0, windows-native-keyring-store 1.1.0, zbus-secret-service-keyring-store 1.0.1 | LICENSE-MIT |
| L0061 | MIT | arbitrary 1.4.2, derive_arbitrary 1.4.2 | LICENSE-MIT |
| L0062 | MIT | arboard 3.7.0 | LICENSE-MIT.txt |
| L0063 | MIT | argon2 0.6.0, crypto-bigint 0.7.12, phc 0.6.1, pkcs1 0.8.0, pkcs5 0.8.1, scrypt 0.12.0, sec1 0.8.1, spki 0.8.1, ssh-encoding 0.4.2, ssh-key 0.7.0 | LICENSE-MIT |
| L0064 | MIT | arrayvec 0.7.8 | LICENSE-MIT |
| L0065 | MIT | as-raw-xcb-connection 1.0.1 | LICENSE-MIT |
| L0066 | MIT | async-broadcast 0.7.2 | LICENSE-MIT |
| L0067 | MIT | atspi 0.29.0, atspi-common 0.13.0, atspi-proxies 0.13.0 | LICENSE-MIT.txt |
| L0068 | MIT | autocfg 1.5.1 | LICENSE-MIT |
| L0069 | MIT | base16ct 1.0.0 | LICENSE-MIT |
| L0070 | MIT | base64 0.22.1 | LICENSE-MIT |
| L0071 | MIT | base64 0.23.1 | LICENSE-MIT |
| L0072 | MIT | base64ct 1.8.3 | LICENSE-MIT |
| L0073 | MIT | bcrypt-pbkdf 0.11.0 | LICENSE-MIT |
| L0074 | MIT | bit-set 0.10.0 | LICENSE-MIT |
| L0075 | MIT | bit-set 0.6.0, bit-vec 0.7.0, bit-vec 0.9.1 | LICENSE-MIT |
| L0076 | MIT | bitflags 1.3.2, bitflags 2.13.2, glob 0.3.4, log 0.4.35, num 0.4.3, num-bigint 0.4.8, num-bigint 0.5.1, num-complex 0.4.6, num-derive 0.4.2, num-integer 0.1.… | LICENSE-MIT |
| L0077 | MIT | blake2 0.11.0 | LICENSE-MIT |
| L0078 | MIT | block-buffer 0.10.4 | LICENSE-MIT |
| L0079 | MIT | block-buffer 0.12.2, block-padding 0.4.2, dbl 0.5.0 | LICENSE-MIT |
| L0080 | MIT | block2 0.5.1, objc2 0.5.2 | generated fallback (MIT) |
| L0081 | MIT | block2 0.6.2, objc-sys 0.3.5, objc2 0.6.5, objc2-encode 4.1.0 | generated fallback (MIT) |
| L0082 | MIT | blowfish 0.10.0 | LICENSE-MIT |
| L0083 | MIT | bstr 1.14.0 | LICENSE-MIT |
| L0084 | MIT | bumpalo 3.20.3 | LICENSE-MIT |
| L0085 | MIT | bytemuck 1.25.2, bytemuck_derive 1.12.0 | LICENSE-MIT |
| L0086 | MIT | bytes 1.12.1 | LICENSE |
| L0087 | MIT | bzip2 0.6.1 | LICENSE-MIT |
| L0088 | MIT | calloop 0.13.0, calloop 0.14.4, smithay-client-toolkit 0.19.2, smithay-client-toolkit 0.20.0 | LICENSE.txt |
| L0089 | MIT | calloop-wayland-source 0.3.0, calloop-wayland-source 0.4.1 | LICENSE.txt |
| L0090 | MIT | cbc 0.2.1, ctr 0.10.1 | LICENSE-MIT |
| L0091 | MIT | cc 1.4.3, cfg-if 1.0.4, filetime 0.2.29, filetime_creation 0.2.0, find-msvc-tools 0.1.11, jobserver 0.1.35, js-sys 0.3.107, pkg-config 0.3.34, scoped-tls 1.0… | LICENSE-MIT |
| L0092 | MIT | ccm 0.6.1, const-oid 0.10.3, cpufeatures 0.3.2, der 0.8.3, pkcs8 0.11.0 | LICENSE-MIT |
| L0093 | MIT | cesu8 1.1.0 | generated fallback (MIT) |
| L0094 | MIT | cexpr 0.6.0 | LICENSE-MIT |
| L0095 | MIT | cfg_aliases 0.2.2 | NOTICES.md |
| L0096 | MIT | cfg_aliases 0.2.2 | LICENSE |
| L0097 | MIT | cgl 0.3.2, core-foundation 0.10.1, core-foundation 0.9.4, core-foundation-sys 0.8.7, core-graphics 0.23.2, core-graphics-types 0.1.3, euclid 0.22.14 | LICENSE-MIT |
| L0098 | MIT | cipher 0.5.2 | LICENSE-MIT |
| L0099 | MIT | cmac 0.8.0, digest 0.10.7, hmac 0.13.0 | LICENSE-MIT |
| L0100 | MIT | cmov 0.5.4, hybrid-array 0.4.16 | LICENSE-MIT |
| L0101 | MIT | color_quant 1.1.0 | LICENSE |
| L0102 | MIT | combine 4.6.7 | LICENSE |
| L0103 | MIT | core_detect 1.0.0 | LICENSE-MIT |
| L0104 | MIT | coreaudio-rs 0.11.3, coreaudio-sys 0.2.18, either 1.19.0, itertools 0.13.0, itertools 0.15.0, petgraph 0.8.3 | LICENSE, LICENSE-MIT |
| L0105 | MIT | cpubits 0.1.1, ssh-cipher 0.4.0 | LICENSE-MIT |
| L0106 | MIT | cpufeatures 0.2.17 | LICENSE-MIT |
| L0107 | MIT | crc 3.4.0 | LICENSE-MIT |
| L0108 | MIT | crc-catalog 2.5.0 | generated fallback (MIT) |
| L0109 | MIT | crc32fast 1.5.0 | LICENSE-MIT |
| L0110 | MIT | crossbeam-channel 0.5.16, crossbeam-utils 0.8.22 | LICENSE-MIT |
| L0111 | MIT | crunchy 0.2.4 | LICENSE |
| L0112 | MIT | crypto-common 0.1.7 | LICENSE-MIT |
| L0113 | MIT | crypto-common 0.2.2 | LICENSE-MIT |
| L0114 | MIT | crypto-primes 0.7.2 | LICENSE-MIT |
| L0115 | MIT | ctutils 0.4.9 | LICENSE-MIT |
| L0116 | MIT | cursor-icon 1.2.0, wayland-csd-frame 0.3.0 | LICENSE, LICENSE-MIT |
| L0117 | MIT | dashmap 6.2.1 | LICENSE |
| L0118 | MIT | dasp_sample 0.11.0 | generated fallback (MIT) |
| L0119 | MIT | data-encoding 2.11.1 | LICENSE |
| L0120 | MIT | data-url 0.3.2, idna 1.1.0, percent-encoding 2.3.2, url 2.5.9 | LICENSE-MIT |
| L0121 | MIT | delegate 0.13.5 | generated fallback (MIT) |
| L0122 | MIT | deranged 0.5.8 | LICENSE-MIT |
| L0123 | MIT | des 0.9.0 | LICENSE-MIT |
| L0124 | MIT | digest 0.11.3 | LICENSE-MIT |
| L0125 | MIT | dispatch 0.2.0 | generated fallback (MIT) |
| L0126 | MIT | dispatch2 0.3.1 | generated fallback (MIT) |
| L0127 | MIT | dlib 0.5.3 | LICENSE.txt |
| L0128 | MIT | document-features 0.2.12 | LICENSE-MIT |
| L0129 | MIT | downcast-rs 1.2.1 | LICENSE-MIT |
| L0130 | MIT | dpi 0.1.2 | LICENSE-LIBM-MIT |
| L0131 | MIT | ecdsa 0.17.1, ed25519 3.0.0, rfc6979 0.6.0, signature 3.0.0 | LICENSE-MIT |
| L0132 | MIT | ecolor 0.38.0 | generated fallback (MIT) |
| L0133 | MIT | eframe 0.38.0, egui 0.38.0, egui-winit 0.38.0, egui_glow 0.38.0, emath 0.38.0, epaint 0.38.0 | generated fallback (MIT) |
| L0134 | MIT | egui-wgpu 0.38.0 | generated fallback (MIT) |
| L0135 | MIT | elliptic-curve 0.14.3, p256 0.14.0, p521 0.14.1, password-hash 0.6.1 | LICENSE-MIT |
| L0136 | MIT | encoding_rs 0.8.44, multiversion_no_op 1.0.0, utf8_iter 1.1.0, utf_types 1.0.0 | LICENSE-MIT |
| L0137 | MIT | enum_dispatch 0.3.13 | LICENSE |
| L0138 | MIT | enumflags2 0.7.12 | LICENSE-MIT |
| L0139 | MIT | enumflags2_derive 0.7.12 | LICENSE-MIT |
| L0140 | MIT | epaint_default_fonts 0.38.0 | Hack-Regular.txt |
| L0141 | MIT | epaint_default_fonts 0.38.0 | emoji-icon-font-mit-license.txt |
| L0142 | MIT | equivalent 1.0.2 | LICENSE-MIT |
| L0143 | MIT | errno 0.3.14 | LICENSE-MIT |
| L0144 | MIT | fallible-iterator 0.3.0 | LICENSE-MIT |
| L0145 | MIT | fallible-streaming-iterator 0.1.9 | LICENSE-MIT |
| L0146 | MIT | fax 0.2.7 | LICENSE |
| L0147 | MIT | fdeflate 0.3.7, image 0.25.10, image-webp 0.2.4 | LICENSE-MIT |
| L0148 | MIT | fearless_simd 1.3.0, kurbo 0.13.1, peniko 0.6.1, polycool 0.4.0 | LICENSE-MIT |
| L0149 | MIT | fearless_simd_macros 0.1.0 | LICENSE-MIT |
| L0150 | MIT | ff 0.14.0 | LICENSE-MIT |
| L0151 | MIT | fiat-crypto 0.3.0 | LICENSE-MIT |
| L0152 | MIT | fixedbitset 0.5.9 | LICENSE-MIT |
| L0153 | MIT | flate2 1.1.9 | LICENSE-MIT |
| L0154 | MIT | float-cmp 0.9.0 | LICENSE |
| L0155 | MIT | font-types 0.12.7, read-fonts 0.46.0, skrifa 0.49.0 | LICENSE-MIT |
| L0156 | MIT | foreign-types 0.5.0, foreign-types-macros 0.2.4, foreign-types-shared 0.3.1 | LICENSE-MIT |
| L0157 | MIT | form_urlencoded 1.2.3 | LICENSE-MIT |
| L0158 | MIT | futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-sink 0.3.34, futures-t… | LICENSE-MIT |
| L0159 | MIT | generic-array 0.14.7 | LICENSE |
| L0160 | MIT | getrandom 0.2.17 | LICENSE-MIT |
| L0161 | MIT | getrandom 0.3.4 | LICENSE-MIT |
| L0162 | MIT | getrandom 0.4.3 | LICENSE-MIT |
| L0163 | MIT | gif 0.14.2 | LICENSE-MIT |
| L0164 | MIT | glifo 0.5.0 | LICENSE-MIT |
| L0165 | MIT | gloo-timers 0.4.1 | generated fallback (MIT) |
| L0166 | MIT | glutin-winit 0.5.0 | LICENSE |
| L0167 | MIT | guillotiere 0.7.0 | LICENSE-MIT |
| L0168 | MIT | harfrust 0.15.0 | LICENSE |
| L0169 | MIT | hashbrown 0.14.5, hashbrown 0.15.5, hashbrown 0.17.1 | LICENSE-MIT |
| L0170 | MIT | hashlink 0.9.1 | LICENSE-MIT |
| L0171 | MIT | hex 0.4.3 | LICENSE-MIT |
| L0172 | MIT | hex-literal 1.1.0 | LICENSE-MIT |
| L0173 | MIT | hkdf 0.13.0 | LICENSE-MIT |
| L0174 | MIT | http 1.6.0 | LICENSE-MIT |
| L0175 | MIT | http-body 1.1.0, http-body-util 0.1.5 | LICENSE |
| L0176 | MIT | httparse 1.10.1 | LICENSE-MIT |
| L0177 | MIT | httpdate 1.0.4 | LICENSE-MIT |
| L0178 | MIT | hyper 1.13.1 | LICENSE |
| L0179 | MIT | hyper-rustls 0.27.11, rustls 0.23.49 | LICENSE-MIT |
| L0180 | MIT | hyper-util 0.1.22 | LICENSE |
| L0181 | MIT | idna_adapter 1.2.2 | LICENSE-MIT |
| L0182 | MIT | imagesize 0.15.0 | LICENSE |
| L0183 | MIT | indexmap 2.14.0 | LICENSE-MIT |
| L0184 | MIT | inout 0.2.6 | LICENSE-MIT |
| L0185 | MIT | ipnet 2.12.3 | LICENSE-MIT |
| L0186 | MIT | jni 0.21.1 | LICENSE-MIT |
| L0187 | MIT | jni 0.22.4 | generated fallback (MIT) |
| L0188 | MIT | jni-macros 0.22.4 | generated fallback (MIT) |
| L0189 | MIT | jni-sys 0.3.1, jni-sys 0.4.1 | LICENSE-MIT |
| L0190 | MIT | jni-sys-macros 0.4.1 | generated fallback (MIT) |
| L0191 | MIT | keccak 0.2.4, zeroize 1.9.0 | LICENSE-MIT |
| L0192 | MIT | libc 0.2.189 | LICENSE-MIT |
| L0193 | MIT | libredox 0.1.20 | LICENSE |
| L0194 | MIT | libsqlite3-sys 0.28.0, rusqlite 0.31.0 | LICENSE |
| L0195 | MIT | litrs 1.0.0 | LICENSE-MIT |
| L0196 | MIT | lock_api 0.4.14, parking_lot 0.12.5, parking_lot_core 0.9.12, rustc_version 0.4.1 | LICENSE-MIT |
| L0197 | MIT | lru-slab 0.1.3 | LICENSE-MIT |
| L0198 | MIT | lz4rip 0.12.20, lz4rip-core 0.7.2, lz4rip-decode 0.11.8, lz4rip-encode 0.10.27 | LICENSE |
| L0199 | MIT | mach2 0.4.3 | LICENSE-MIT |
| L0200 | MIT | md-5 0.11.0, sha1 0.11.0, sha2 0.11.3 | LICENSE-MIT |
| L0201 | MIT | md4 0.11.0 | LICENSE-MIT |
| L0202 | MIT | memmap2 0.9.11 | LICENSE-MIT |
| L0203 | MIT | memoffset 0.9.1 | LICENSE |
| L0204 | MIT | miniz_oxide 0.8.9 | LICENSE |
| L0205 | MIT | miniz_oxide 0.8.9 | LICENSE-MIT.md |
| L0206 | MIT | mio 1.2.4 | LICENSE |
| L0207 | MIT | ml-dsa 0.1.3, primefield 0.14.0 | LICENSE-MIT |
| L0208 | MIT | module-lattice 0.2.7 | LICENSE-MIT |
| L0209 | MIT | naga 30.0.2, naga-types 30.0.2, wgpu 30.0.2, wgpu-core 30.0.2, wgpu-core-deps-windows-linux-android 30.0.2, wgpu-hal 30.0.2, wgpu-naga-bridge 30.0.2, wgpu-ty… | LICENSE.MIT |
| L0210 | MIT | ndk 0.8.0, ndk 0.9.0 | generated fallback (MIT) |
| L0211 | MIT | ndk-context 0.1.1, ndk-sys 0.5.0+25.2.9519653, ndk-sys 0.6.0+11769913 | generated fallback (MIT) |
| L0212 | MIT | nix 0.31.4 | LICENSE |
| L0213 | MIT | nohash-hasher 0.2.0 | LICENSE-MIT |
| L0214 | MIT | nom 7.1.3, nom 8.0.0 | LICENSE |
| L0215 | MIT | normpath 1.5.2 | LICENSE-MIT |
| L0216 | MIT | nt-time 0.8.1 | generated fallback (MIT) |
| L0217 | MIT | num-conv 0.2.2 | LICENSE-MIT |
| L0218 | MIT | objc2-app-kit 0.2.2, objc2-app-kit 0.3.2 | generated fallback (MIT) |
| L0219 | MIT | objc2-cloud-kit 0.2.2 | generated fallback (MIT) |
| L0220 | MIT | objc2-contacts 0.2.2 | generated fallback (MIT) |
| L0221 | MIT | objc2-core-data 0.2.2 | generated fallback (MIT) |
| L0222 | MIT | objc2-core-foundation 0.3.2 | generated fallback (MIT) |
| L0223 | MIT | objc2-core-graphics 0.3.2 | generated fallback (MIT) |
| L0224 | MIT | objc2-core-image 0.2.2 | generated fallback (MIT) |
| L0225 | MIT | objc2-core-location 0.2.2 | generated fallback (MIT) |
| L0226 | MIT | objc2-foundation 0.2.2, objc2-foundation 0.3.2 | generated fallback (MIT) |
| L0227 | MIT | objc2-io-surface 0.3.2 | generated fallback (MIT) |
| L0228 | MIT | objc2-link-presentation 0.2.2 | generated fallback (MIT) |
| L0229 | MIT | objc2-metal 0.2.2 | generated fallback (MIT) |
| L0230 | MIT | objc2-quartz-core 0.2.2 | generated fallback (MIT) |
| L0231 | MIT | objc2-symbols 0.2.2 | generated fallback (MIT) |
| L0232 | MIT | objc2-ui-kit 0.2.2, objc2-ui-kit 0.3.2 | generated fallback (MIT) |
| L0233 | MIT | objc2-uniform-type-identifiers 0.2.2 | generated fallback (MIT) |
| L0234 | MIT | objc2-user-notifications 0.2.2 | generated fallback (MIT) |
| L0235 | MIT | opener 0.8.5 | LICENSE-THIRD-PARTY |
| L0236 | MIT | orbclient 0.3.55 | LICENSE |
| L0237 | MIT | os_pipe 1.2.4 | LICENSE |
| L0238 | MIT | p384 0.14.0 | LICENSE-MIT |
| L0239 | MIT | pbkdf2 0.13.0 | LICENSE-MIT |
| L0240 | MIT | pem-rfc7468 1.0.0 | LICENSE-MIT |
| L0241 | MIT | phf 0.14.0, phf_generator 0.14.0, phf_macros 0.14.0, phf_shared 0.14.0 | LICENSE |
| L0242 | MIT | pico-args 0.5.0 | LICENSE |
| L0243 | MIT | plain 0.2.3 | LICENSE-MIT |
| L0244 | MIT | png 0.18.1 | LICENSE-MIT |
| L0245 | MIT | poly1305 0.9.1 | LICENSE-MIT |
| L0246 | MIT | powerfmt 0.2.0 | LICENSE-MIT |
| L0247 | MIT | primeorder 0.14.0 | LICENSE-MIT |
| L0248 | MIT | profiling 1.0.18 | generated fallback (MIT) |
| L0249 | MIT | quick-error 2.0.1 | LICENSE-MIT |
| L0250 | MIT | quick-xml 0.41.0 | LICENSE-MIT.md |
| L0251 | MIT | quinn 0.11.12, quinn-proto 0.11.19, quinn-udp 0.5.16 | LICENSE-MIT |
| L0252 | MIT | r-efi 5.3.0, r-efi 6.0.0 | generated fallback (MIT) |
| L0253 | MIT | rand 0.10.5 | LICENSE-MIT |
| L0254 | MIT | rand_core 0.10.1 | LICENSE-MIT |
| L0255 | MIT | rand_pcg 0.10.3 | LICENSE-MIT |
| L0256 | MIT | raw-window-handle 0.6.2 | LICENSE-MIT.md |
| L0257 | MIT | redox_syscall 0.4.1, redox_syscall 0.5.18, redox_syscall 0.9.2 | LICENSE |
| L0258 | MIT | renderdoc-sys 1.1.0 | LICENSE-MIT |
| L0259 | MIT | reqwest 0.12.28 | LICENSE-MIT |
| L0260 | MIT | resvg 0.50.0, usvg 0.50.0 | LICENSE-MIT |
| L0261 | MIT | rgb 0.8.53 | LICENSE |
| L0262 | MIT | roxmltree 0.21.3 | LICENSE-MIT |
| L0263 | MIT | rustls-pki-types 1.16.0 | LICENSE-MIT |
| L0264 | MIT | salsa20 0.11.0 | LICENSE-MIT |
| L0265 | MIT | same-file 1.0.6, winapi-util 0.1.11 | LICENSE-MIT |
| L0266 | MIT | scopeguard 1.2.0 | LICENSE-MIT |
| L0267 | MIT | secret-service 5.2.0 | LICENSE-MIT |
| L0268 | MIT | security-framework 3.7.0, security-framework-sys 2.17.0 | LICENSE-MIT |
| L0269 | MIT | serde_spanned 1.1.3, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.13+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, toml_writer 1.2.0+spe… | LICENSE-MIT |
| L0270 | MIT | serde_urlencoded 0.7.1 | LICENSE-MIT |
| L0271 | MIT | serdect 0.4.3 | LICENSE-MIT |
| L0272 | MIT | sha2 0.10.9 | LICENSE-MIT |
| L0273 | MIT | shake 0.1.0, sponge-cursor 0.1.0 | LICENSE-MIT |
| L0274 | MIT | shlex 1.3.0, shlex 2.0.1 | LICENSE-MIT |
| L0275 | MIT | signal-hook-registry 1.4.8 | LICENSE-MIT |
| L0276 | MIT | simd-adler32 0.3.10 | LICENSE.md |
| L0277 | MIT | simplecss 0.2.2 | LICENSE-MIT |
| L0278 | MIT | siphasher 1.0.3 | generated fallback (MIT) |
| L0279 | MIT | slab 0.4.12 | LICENSE |
| L0280 | MIT | smallvec 1.16.6 | LICENSE-MIT |
| L0281 | MIT | smb2 0.44.0 | LICENSE-MIT |
| L0282 | MIT | smithay-clipboard 0.7.3 | LICENSE |
| L0283 | MIT | ssh-derive 0.4.2 | LICENSE-MIT |
| L0284 | MIT | stable_deref_trait 1.2.1 | LICENSE-MIT |
| L0285 | MIT | static_assertions 1.1.0 | LICENSE-MIT |
| L0286 | MIT | strict-num 0.1.1 | LICENSE |
| L0287 | MIT | svgtypes 0.16.2, ttf-parser 0.25.1 | LICENSE-MIT |
| L0288 | MIT | synstructure 0.13.2 | LICENSE |
| L0289 | MIT | tar 0.4.47 | LICENSE-MIT |
| L0290 | MIT | tempfile 3.27.0 | LICENSE-MIT |
| L0291 | MIT | tiff 0.11.3 | LICENSE |
| L0292 | MIT | time 0.3.55, time-core 0.1.9, time-macros 0.2.32 | LICENSE-MIT |
| L0293 | MIT | tinyvec 1.13.3 | LICENSE-MIT.md |
| L0294 | MIT | tokio 1.54.2, tokio-util 0.7.20 | LICENSE |
| L0295 | MIT | tokio-macros 2.7.2 | LICENSE |
| L0296 | MIT | tokio-rustls 0.26.6 | LICENSE-MIT |
| L0297 | MIT | tower 0.5.3, tower-layer 0.3.3, tower-service 0.3.3 | LICENSE |
| L0298 | MIT | tower-http 0.6.11 | LICENSE |
| L0299 | MIT | tracing 0.1.44, tracing-attributes 0.1.31, tracing-core 0.1.36 | LICENSE |
| L0300 | MIT | trash 5.4.2 | LICENSE.txt |
| L0301 | MIT | tree_magic_mini 3.2.2 | LICENSE |
| L0302 | MIT | try-lock 0.2.5 | LICENSE |
| L0303 | MIT | type-map 0.5.1 | LICENSE-MIT |
| L0304 | MIT | typenum 1.20.1 | LICENSE-MIT |
| L0305 | MIT | uds_windows 1.2.1 | LICENSE |
| L0306 | MIT | unicode-properties 0.1.5, unicode-segmentation 1.13.3, unicode-width 0.1.14 | LICENSE-MIT |
| L0307 | MIT | universal-hash 0.6.1 | LICENSE-MIT |
| L0308 | MIT | urlencoding 2.1.3 | LICENSE |
| L0309 | MIT | uuid 1.29.3 | LICENSE-MIT |
| L0310 | MIT | vcpkg 0.2.15 | LICENSE-MIT |
| L0311 | MIT | vello_common 0.4.0, vello_cpu 0.4.0 | LICENSE-MIT |
| L0312 | MIT | version_check 0.9.5 | LICENSE-MIT |
| L0313 | MIT | want 0.3.2 | LICENSE |
| L0314 | MIT | wayland-backend 0.3.17, wayland-client 0.31.15, wayland-cursor 0.31.14, wayland-protocols 0.32.13, wayland-protocols-experimental 20250721.0.1, wayland-proto… | LICENSE.txt |
| L0315 | MIT | wayland-protocols 0.32.13 | COPYING |
| L0316 | MIT | web-time 1.1.0 | LICENSE-MIT |
| L0317 | MIT | weezl 0.1.12 | LICENSE-MIT |
| L0318 | MIT | windows 0.54.0, windows 0.62.2, windows-collections 0.3.2, windows-core 0.54.0, windows-core 0.62.2, windows-future 0.3.2, windows-implement 0.60.2, windows-… | license-mit |
| L0319 | MIT | winnow 1.0.4 | LICENSE-MIT |
| L0320 | MIT | winresource 0.1.34 | LICENSE |
| L0321 | MIT | wl-clipboard-rs 0.9.5 | LICENSE-MIT |
| L0322 | MIT | wnaf 0.14.1 | LICENSE-MIT |
| L0323 | MIT | x11rb 0.13.2, x11rb-protocol 0.13.2 | LICENSE-MIT |
| L0324 | MIT | xcursor 0.3.11 | LICENSE |
| L0325 | MIT | xkbcommon-dl 0.4.2 | LICENSE |
| L0326 | MIT | xkeysym 0.2.1 | LICENSE-MIT |
| L0327 | MIT | xml-rs 0.8.29 | LICENSE |
| L0328 | MIT | zbus 5.19.0, zbus_macros 5.19.0, zbus_names 4.3.5, zbus_xml 5.2.1, zvariant 5.15.1, zvariant_derive 5.15.1 | LICENSE |
| L0329 | MIT | zcheapstr 1.4.0 | LICENSE |
| L0330 | MIT | zerocopy 0.8.56, zerocopy-derive 0.8.56 | LICENSE-MIT |
| L0331 | MIT | zip 2.4.2 | LICENSE |
| L0332 | MIT | zune-core 0.5.3, zune-jpeg 0.5.15 | LICENSE-MIT |
| L0333 | OFL-1.1 | epaint_default_fonts 0.38.0 | OFL.txt |
| L0334 | OFL-1.1 | PikoViewer UI (Sarasa Gothic SC Regular subset) bundled | SarasaGothicSC-LICENSE.txt |
| L0335 | Ubuntu-font-1.0 | epaint_default_fonts 0.38.0 | UFL.txt |
| L0336 | Unicode-3.0 | icu_collections 2.3.0, icu_locale_core 2.3.0, icu_normalizer 2.3.0, icu_normalizer_data 2.3.0, icu_properties 2.3.0, icu_properties_data 2.3.0, icu_provider … | LICENSE |
| L0337 | Unicode-3.0 | unicode-ident 1.0.24 | LICENSE-UNICODE |
| L0338 | Unicode-3.0 | unicode-properties 0.1.5 | LICENSE-UNICODE |
| L0339 | Zlib | foldhash 0.1.5, foldhash 0.2.0 | LICENSE |
| L0340 | Zlib | slotmap 1.1.1 | LICENSE |

---

Generated by `scripts/generate_third_party_notices.py` from `Cargo.lock` and bundled asset metadata. Re-run after updating dependencies or bundled assets.
