# 跨平台（Windows / macOS / Linux）说明

> 更新时间：2026-12-17  
> 结论：**可以跨平台运行**，核心依赖（egui/eframe glow、image、rusqlite bundled、resvg、Encoding_rs、cpal、trash、arboard、opener）都支持三大桌面平台。  
> 当前状态：**Windows 与 macOS（Apple Silicon，macOS 27.2.1）及 Ubuntu 24.04 x86_64 均已实机构建、测试、clippy 与截图冒烟验证**（Linux 在 Xvfb + 软件 OpenGL 下完成）；真实桌面剪贴板/壁纸/输入法与真实 SMB/WebDAV/SFTP 服务仍待手动验证。

## 1. 已修复的跨平台阻塞项

| 项目 | 原问题 | 修复 |
|---|---|---|
| `Cargo.toml` 依赖分组 | `crossbeam-channel`、`rusqlite`、`sha2`、`image`、`zip`、`sevenz-rust` 被误放在 `[target.'cfg(windows)'.dependencies]` 下，macOS/Linux 根本无法编译 | 移回通用 `[dependencies]`，Windows 专属只剩 `windows-sys` |
| 图标资源 | 运行时从 `env!("CARGO_MANIFEST_DIR")/assets/icons` 读 SVG，打包后的二进制换目录就丢图标 | `include_bytes!` 编译期嵌入 23 个 SVG |
| 配置/缓存目录 | 只认 `%APPDATA%` 或 `~/.PikoViewer` | Windows `%APPDATA%\PikoViewer`；macOS `~/Library/Application Support/PikoViewer` + `~/Library/Caches/PikoViewer`；Linux `$XDG_CONFIG_HOME/PikoViewer`（默认 `~/.config`）+ `$XDG_CACHE_HOME/PikoViewer`（默认 `~/.cache`） |
| ZIP 旧式文件名 | GBK 解码只支持 Windows（`MultiByteToWideChar`） | 改用纯 Rust `encoding_rs`，三大平台都能正确解码 UTF-8 / GBK，失败回退 CP437 |
| 字体 | Linux 只列了少量路径，缺少 CJK 字体时中文会变方块 | 应用内嵌 Sarasa Gothic SC Regular 的 OFL-1.1 子集作为默认字体，可在设置中切换系统默认或 `<data dir>/fonts/` 下的自定义 `.ttf/.otf`；保留 Linux 常见发行版字体路径与 `fc-match` 动态回退 |
| FFmpeg 查找 | 只认 `FFMPEG_DIR` 和 Windows 固定路径 | macOS 增加 `/opt/homebrew/bin`、`/usr/local/bin`；Linux 增加 `/usr/bin`、`/usr/local/bin`、`/snap/bin`；最终回退 PATH |
| 平台集成 | “在资源管理器中显示”非 Windows 全部走 `xdg-open`；壁纸不支持非 Windows | macOS `open -R`、`osascript` 设壁纸；Linux `xdg-open`、`gsettings`/`feh` 设壁纸（不支持时返回中文提示） |
| 磁盘/挂载点 | 非 Windows 只显示 `/` | macOS 列出 `/Volumes/*`；Linux 列出 `/media/$USER/*`、`/run/media/$USER/*`、`/mnt/*` |
| 快速访问目录 | 写死 `~/Pictures` 等 | Linux 解析 `~/.config/user-dirs.dirs`（XDG 用户目录），自动适配中文系统目录 |
| 测试 | 多个排序/隐藏文件测试依赖 Windows 路径分隔符 | 改为平台无关路径；`paths` 增加 Unix 根路径组件测试；GBK 单测全平台运行 |

## 2. 平台行为差异与限制

- **窗口位置 clamp**：Windows 通过 `GetSystemMetrics` 获取虚拟桌面范围并 clamp；macOS/Linux 目前不做越界位置修正（`virtual_screen_points` 返回 `None`）。如需完善可引入 `winit`/平台 API 枚举显示器。
- **音频输出**：`cpal` 跨平台；Linux 编译依赖 ALSA 开发包，运行依赖 `libasound2`；macOS 依赖 CoreAudio。无可用输出设备时视频静默播放，不影响其他功能。
- **视频/音频解码**：依赖外部 `ffmpeg`/`ffprobe`，不随应用打包；截图冒烟相关的视频功能同样依赖 FFmpeg。
- **剪贴板图片**：`arboard` 在 Linux 上按 X11 / Wayland 会话能力工作，Wayland 下图片剪贴板能力受桌面环境限制；文本剪贴板正常。
- **壁纸**：Linux 支持 GNOME 风格 `gsettings` 或 `feh`；KDE/XFCE 等桌面可能返回“当前桌面环境暂不支持设置壁纸”。
- **文件系统监听**：目前基于目录 `mtime` 轮询，三平台一致，不依赖平台 API。
- **中文文件名/路径**：macOS/Linux 使用 UTF-8 系统路径；ZIP 旧式文件名已用 `encoding_rs` 统一解码。
- **便携模式**：在可执行文件同目录放置 `portable.flag` 后，配置、缩略图/远程缓存与语言包统一保存到该目录下的 `data/`（缓存位于 `data/cache/`），不写注册表；三大平台行为一致。
- **多语言**：内置简体中文与 English；自定义语言包放在 `<数据目录>/lang/*.json`（便携模式对应 `<exe>/data/lang/`）。egui 对 RTL 文本支持有限。
- **SMB/Samba**：使用纯 Rust `smb2` + `tokio`，无系统 SMB 库/FFI 依赖，三平台一致；支持多条共享/子目录路径，每条作为目录树根节点；需要目标主机 TCP 445（或主机字段显式指定端口）可达。SMB 远程视频播放需系统 FFmpeg，并将视频下载到应用缓存目录（Windows `%LOCALAPPDATA%` 不在使用，统一为 `%APPDATA%\PikoViewer` 缓存；macOS `~/Library/Caches/PikoViewer`；Linux `$XDG_CACHE_HOME/PikoViewer`）。已保存 SMB 密码通过 `keyring` 存入系统凭据库（Windows Credential Manager / macOS Keychain / Linux Secret Service），`settings.json` 不保存明文密码；Linux 无 Secret Service 守护进程时保存密码会失败并给出提示。
- **WebDAV / SFTP**：通过 `src/remote.rs` 统一接入目录树、扫描、缩略图、预览、查看器与视频缓存管线。WebDAV 使用 `reqwest`（rustls）与 `roxmltree` 解析 PROPFIND，支持 HTTP/HTTPS、Basic 认证、可选自签名证书放行；SFTP 使用纯 Rust `russh` + `russh-sftp`，支持密码或私钥文件。连接与密码存储与 SMB 共用设置页“网络连接”区域；SFTP 使用当前用户 `~/.ssh/known_hosts` 校验主机密钥：首次连接按 TOFU 自动记录，已有记录与服务器密钥不一致（包括算法不同）时拒绝连接，known_hosts 读写失败时同样 fail closed。

## 3. 各平台编译说明

### 3.1 通用准备

- **Rust**：安装 Rust stable（推荐使用 [rustup](https://rustup.rs/)）。项目 `Cargo.toml` 要求 `rust-version = 1.95`（edition 2024），macOS/Linux/Windows 实机验证使用 Rust 1.97.1–1.100.1。
- **开发检查组件**（可选）：`rustup component add rustfmt clippy`。
- **C 编译器**：`rusqlite` 使用 bundled SQLite，需要目标平台的 C 编译器；归档（tar/zip/7z 压缩）、SMB、凭据库等其余依赖为纯 Rust 或系统 API，无需额外的 cmake/nasm。
- **FFmpeg（可选）**：只有视频/音频播放和视频缩略图需要；不安装不影响图片、GIF、压缩包和远程图片浏览。
- **当前不提供 .app / 安装包**：三平台都直接生成单个可执行文件，可配合 `portable.flag` 便携运行。

常用命令（必须先完成下方对应平台的前置依赖）：

```bash
# 安装 Rust（如尚未安装；Windows 可使用 rustup-init.exe）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
source "$HOME/.cargo/env"

# 开发构建 / 发布构建（LTO）
cargo build
cargo build --release

# 运行（目录参数可省略）
cargo run --release -- "/path/to/Pictures"

# 质量检查（开发环境执行）
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

发布产物路径：

| 平台 | 产物 | 已验证大小（参考） |
|---|---|---:|
| Windows | `target\release\PikoViewer.exe` | ~18.5 MB |
| macOS | `target/release/PikoViewer` | ~14 MB (arm64) |
| Linux | `target/release/PikoViewer` | ~26 MB (x86_64) |

> 交叉编译不推荐：Linux 需要 ALSA/X11/Wayland/OpenGL 开发库，macOS 需要 Xcode SDK/CoreAudio，Windows 需要 MSVC；请直接在目标系统（或三平台 CI）上构建。Windows 上交叉 `cargo check --target x86_64-unknown-linux-gnu` 会因缺少 Linux sysroot 的 ALSA pkg-config 而失败，这是环境限制。

### 3.2 Windows（MSVC，已验证）

前置条件：

- Windows 10/11 x64。
- **Visual Studio Build Tools**（安装“使用 C++ 的桌面开发”工作负载），提供 MSVC `link.exe`、Windows SDK 和 C 编译器；仅安装 Rust 而不安装它会在链接阶段报 `link.exe not found`。
- Rust MSVC 工具链（rustup 默认即可）：

```powershell
rustup default stable-x86_64-pc-windows-msvc
rustup component add rustfmt clippy
cargo build --release
.\target\release\PikoViewer.exe "D:\Pictures"
```

说明：

- Windows 不需要 `pkg-config`、ALSA、X11 等依赖；`build.rs` 使用 `winresource` 嵌入 exe 图标。
- 可选 FFmpeg：下载官方 Windows 构建，把 `ffmpeg.exe` / `ffprobe.exe` 放入 `PATH`，或设置 `FFMPEG_DIR` 指向含 `bin\ffmpeg.exe` 的目录。
- 长路径 I/O 已通过 `io_path` 自动转换为 `\\?\` 形式。
- 未签名新 exe 可能触发 SmartScreen；这属于 Windows 对未签名程序的正常提示。

### 3.3 macOS（Apple Silicon 与 Intel 已实机验证，2026-12-18）

前置条件：

- macOS，安装 Xcode Command Line Tools（或完整 Xcode）：
  ```bash
  xcode-select --install
  ```
- 通过 rustup 安装 Rust stable：
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
  source "$HOME/.cargo/env"
  rustup component add rustfmt clippy
  ```
- 构建与运行：
  ```bash
  cargo build --release
  ./target/release/PikoViewer "$HOME/Pictures"
  ```

说明：

- `cpal` 的 `coreaudio-sys` 构建时通过 bindgen 使用 libclang；若报找不到 libclang：
  ```bash
  brew install llvm
  export LIBCLANG_PATH="$(brew --prefix llvm)/lib"
  ```
- 可选 FFmpeg：`brew install ffmpeg`；或放入 `PATH` / 设置 `FFMPEG_DIR`。
- 中文字体：应用内嵌 Sarasa Gothic SC 子集，系统自带 PingFang / Hiragino 作为后备；设置页可切换系统默认或 `<data dir>/fonts/` 下的自定义 `.ttf/.otf` 字体。
- 实测环境：macOS 27.2.1 arm64、Xcode 自带 Apple clang 21、Rust stable 1.100.1；`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（当时 85 passed；1.0.0 当前 Windows 144 / Unix 140）、`cargo build --release` 及 `scripts/smoke_screenshots.py` 四个 GUI 冒烟场景（2444×1316）全部通过。
- Intel 实测环境：macOS 26.7.3 x86_64（Intel Core i7-1068NG7）、Rust stable 1.100.1；`cargo build --release`、大图概览尺寸与胶片栏滚轮回归测试、以及 3648×5472 JPG 查看器冒烟均通过。Apple Silicon 与 Intel 均已实机验证。

### 3.4 Linux（Ubuntu 24.04 x86_64 已实机验证，2026-12-17）

#### Ubuntu / Debian

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential pkg-config \
  libasound2-dev \
  libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev \
  libfontconfig1-dev fontconfig fonts-noto-cjk
# 可选（视频/音频）：
# sudo apt-get install -y ffmpeg

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
source "$HOME/.cargo/env"
rustup component add rustfmt clippy

cargo build --release
./target/release/PikoViewer "$HOME/Pictures"
```

各依赖作用：

- `build-essential pkg-config`：C 编译器/链接器（bundled SQLite）及 pkg-config 探测。
- `libasound2-dev`：`cpal` 的 ALSA 音频后端。
- `libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev`：eframe/winit/glutin 的 X11、Wayland 与 OpenGL 构建依赖。
- `libfontconfig1-dev fontconfig`：字体配置/中文字体查找；`fonts-noto-cjk` 提供系统 CJK 回退字体（缺失时仍可使用内置 Sarasa 子集，生僻字可能回退失败，debug 日志会记录 `fonts: no system CJK font found`）。
- 可选 `ffmpeg`：视频/音频播放。
- 远程协议密码保存依赖桌面 Secret Service（GNOME Keyring / KWallet）；纯服务器/无桌面会话下保存 SMB/WebDAV/SFTP 密码会失败并给出提示。

**无头环境运行 GUI 冒烟**（CI 或服务器无显示器）：

```bash
sudo apt-get install -y \
  xvfb libgl1-mesa-dri libegl1 \
  libxcursor1 libxrandr2 libxi6 libxinerama1 \
  libxkbcommon-x11-0 libxrender1 libxfixes3
Xvfb :99 -screen 0 1280x820x24 >/tmp/xvfb.log 2>&1 &
XVFB_PID=$!
sleep 2
DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1 \
  python3 scripts/smoke_screenshots.py \
  --exe target/release/PikoViewer --out-dir /tmp/piko-smoke
kill "$XVFB_PID"
```

实测环境：Ubuntu 24.04.3 LTS x86_64、Rust stable 1.100.1；`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（当时 85 passed；1.0.0 当前 Windows 144 / Unix 140）、`cargo build --release`（约 26MB）全部通过；无头 Xvfb + `LIBGL_ALWAYS_SOFTWARE=1` 下四个 GUI 冒烟场景（1280×820）通过。

#### Fedora

```bash
sudo dnf install -y \
  gcc gcc-c++ make pkgconf-pkg-config alsa-lib-devel \
  libX11-devel libxkbcommon-devel wayland-devel mesa-libGL-devel \
  fontconfig-devel google-noto-sans-cjk-fonts
# 可选：sudo dnf install -y ffmpeg
cargo build --release
```

#### Arch Linux

```bash
sudo pacman -S --needed \
  base-devel pkgconf alsa-lib libx11 libxkbcommon \
  wayland mesa fontconfig noto-fonts-cjk
# 可选：sudo pacman -S --needed ffmpeg
cargo build --release
```

## 4. 平台相关代码位置

- `src/platform.rs`：资源管理器/访达定位、壁纸、默认程序、剪贴板、回收站、文件系统根目录、XDG 用户目录
- `src/paths.rs`：`io_path`（仅 Windows 长路径 `\\?\`）、配置/缓存目录、归档虚拟路径（内部 NUL 分隔，展示为 `archive!/inner`，跨平台无歧义）
- `src/fs_scan.rs`：`home_dir`、隐藏/系统文件判断（Windows 属性 / Unix 点文件）
- `src/media/video.rs`：FFmpeg 发现与视频解码；`src/media/audio.rs`：cpal 音频
- `src/archive.rs`：ZIP / 7z / tar 家族读取（`tar`、纯 Rust `flate2`/`bzip2`/`lzma-rust2`，跨平台无 C 构建依赖）；ZIP 文件名 UTF-8/GBK/CP437 解码（`encoding_rs`）
- `src/remote.rs`：远程文件系统统一抽象（路径判断/父级/面包屑/目录列表/元数据/读取/本地缓存分发与连接枚举）；`src/smb.rs`：SMB/Samba 连接与远程路径/缓存（纯 Rust `smb2`）；`src/webdav.rs`：WebDAV 客户端；`src/sftp.rs`：SFTP 客户端；`src/secrets.rs`：系统凭据库封装（Windows Credential Manager / macOS Keychain / Linux Secret Service）
- `src/i18n.rs`：界面多语言、系统语言检测（Windows `GetUserDefaultLocaleName` / Unix `LC_ALL` `LANG` / macOS `AppleLocale`）、自定义语言包加载
- `.github/workflows/ci.yml`：Windows/macOS/Ubuntu 三平台 fmt + clippy + test 矩阵
- `.github/workflows/release.yml`：`v*` tag / `workflow_dispatch` 发布构建，产出 Windows 签名 EXE + 便携 ZIP、macOS arm64/x64 `.app` ZIP、Linux x64/arm64 ZIP 共 6 种包与 `SHA256SUMS.txt`；打包脚本位于 `scripts/package-{windows.ps1,macos.sh,linux.sh}`，Windows 签名校验位于 `scripts/verify-windows-signatures.ps1`

## 5. 验证命令

```bash
# 依赖是否能针对目标平台解析
cargo tree --target x86_64-unknown-linux-gnu -e normal --depth 1
cargo tree --target aarch64-apple-darwin -e normal --depth 1

# 在各自平台执行（Windows/macOS/Linux）
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release

# GUI 截图冒烟（桌面环境；Linux 无头环境见 3.4 Xvfb 命令）
python3 scripts/smoke_screenshots.py --exe target/release/PikoViewer
# Windows:
# python scripts\smoke_screenshots.py --exe target\release\PikoViewer.exe
```

- 测试数量随平台条件编译略有差异：Windows 为 **144 passed**，macOS / Linux 为 **140 passed**（4 个 Windows 专属路径/UNC 测试不在 Unix 上运行）。
- 当前 CI（`.github/workflows/ci.yml`）在 Windows / macOS / Ubuntu 上执行 fmt、clippy、test、release build；Linux job 额外生成 LLVM `lcov.info` 覆盖率报告并上传 artifact。发布工作流已手动触发验证，5 个构建 job 与 release 汇总 job 全部成功。
- `scripts/generate_third_party_notices.py` 可在依赖变化后重新生成三方声明；`scripts/smoke_screenshots.py` 可生成临时图片和 `.tar.gz` 归档并校验四张 PNG 截图。
- 各平台真实桌面环境下的剪贴板、壁纸、输入法、系统凭据库弹窗以及真实 SMB/WebDAV/SFTP 连接仍需在对应环境手动验证；CI 不覆盖这些 GUI/网络交互。
