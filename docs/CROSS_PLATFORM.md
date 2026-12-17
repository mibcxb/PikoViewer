# 跨平台（Windows / macOS / Linux）说明

> 更新时间：2026-12-17  
> 结论：**可以跨平台运行**，核心依赖（egui/eframe glow、image、rusqlite bundled、resvg、Encoding_rs、cpal、trash、arboard、opener）都支持三大桌面平台。  
> 当前状态：**Windows 与 macOS（Apple Silicon，macOS 27.2.1）及 Ubuntu 24.04 x86_64 均已实机构建、测试、clippy 与截图冒烟验证**（Linux 在 Xvfb + 软件 OpenGL 下完成）；真实桌面剪贴板/壁纸/输入法与 SMB NAS 仍待手动验证。

## 1. 已修复的跨平台阻塞项

| 项目 | 原问题 | 修复 |
|---|---|---|
| `Cargo.toml` 依赖分组 | `crossbeam-channel`、`rusqlite`、`sha2`、`image`、`zip`、`sevenz-rust` 被误放在 `[target.'cfg(windows)'.dependencies]` 下，macOS/Linux 根本无法编译 | 移回通用 `[dependencies]`，Windows 专属只剩 `windows-sys` |
| 图标资源 | 运行时从 `env!("CARGO_MANIFEST_DIR")/assets/icons` 读 SVG，打包后的二进制换目录就丢图标 | `include_bytes!` 编译期嵌入 23 个 SVG |
| 配置/缓存目录 | 只认 `%APPDATA%` 或 `~/.PikoViewer` | Windows `%APPDATA%\PikoViewer`；macOS `~/Library/Application Support/PikoViewer` + `~/Library/Caches/PikoViewer`；Linux `$XDG_CONFIG_HOME/PikoViewer`（默认 `~/.config`）+ `$XDG_CACHE_HOME/PikoViewer`（默认 `~/.cache`） |
| ZIP 旧式文件名 | GBK 解码只支持 Windows（`MultiByteToWideChar`） | 改用纯 Rust `encoding_rs`，三大平台都能正确解码 UTF-8 / GBK，失败回退 CP437 |
| 字体 | Linux 只列了少量路径，缺少 CJK 字体时中文会变方块 | 增加 Linux 常见发行版字体路径；Linux 额外用 `fc-match` 动态查找中文字体 |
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
- **便携模式**：在可执行文件同目录放置 `portable.flag` 后，配置、缩略图/SMB 缓存与语言包统一保存到该目录下的 `data/`（缓存位于 `data/cache/`），不写注册表；三大平台行为一致。
- **多语言**：内置简体中文与 English；自定义语言包放在 `<数据目录>/lang/*.json`（便携模式对应 `<exe>/data/lang/`）。egui 对 RTL 文本支持有限。
- **SMB/Samba**：使用纯 Rust `smb2` + `tokio`，无系统 SMB 库/FFI 依赖，三平台一致；支持多条共享/子目录路径，每条作为目录树根节点；需要目标主机 TCP 445（或主机字段显式指定端口）可达。SMB 远程视频播放需系统 FFmpeg，并将视频下载到应用缓存目录（Windows `%LOCALAPPDATA%` 不在使用，统一为 `%APPDATA%\PikoViewer` 缓存；macOS `~/Library/Caches/PikoViewer`；Linux `$XDG_CACHE_HOME/PikoViewer`）。已保存 SMB 密码通过 `keyring` 存入系统凭据库（Windows Credential Manager / macOS Keychain / Linux Secret Service），`settings.json` 不保存明文密码；Linux 无 Secret Service 守护进程时保存密码会失败并给出提示。

## 3. 各平台构建依赖

### Windows（已验证）
- Rust stable / MSVC 工具链，Visual Studio C++ Build Tools（`rusqlite` bundled 和若干 C 依赖需要）
- FFmpeg 可选：放进 PATH，或设置 `FFMPEG_DIR`，或放到 `C:\ffmpeg\...\bin`

### macOS（Apple Silicon 已实机验证，2026-12-17）
```bash
xcode-select --install          # clang / SDK / 系统框架
cargo build --release
```
- 实测环境：macOS 27.2.1 arm64、Xcode 自带 Apple clang 21、Rust stable 1.100.1；`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（85 passed，Windows 另有 3 个 Windows 专属测试）、`cargo build --release` 及 `scripts/smoke_screenshots.py` 四个 GUI 冒烟场景（2444×1316）全部通过。
- `cpal` 的 `coreaudio-sys` 构建时需要 libclang；若报找不到 libclang：
  ```bash
  brew install llvm
  export LIBCLANG_PATH="$(brew --prefix llvm)/lib"
  ```
- FFmpeg 可选：`brew install ffmpeg`
- 中文字体：系统自带 PingFang / Hiragino；无需额外安装

### Ubuntu / Debian（Ubuntu 24.04 x86_64 已实机验证，2026-12-17）
```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential pkg-config \
  libasound2-dev \
  libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev \
  ffmpeg fontconfig fonts-noto-cjk
cargo build --release
```
- 实测环境：Ubuntu 24.04.3 LTS x86_64、Rust stable 1.100.1；`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`（85 passed）、`cargo build --release`（约 26MB）全部通过；无头环境下使用 `Xvfb` + `LIBGL_ALWAYS_SOFTWARE=1` 运行 `scripts/smoke_screenshots.py`，四个 GUI 冒烟场景（1280×820）通过。
- 无头冒烟需额外运行库：`xvfb`、`libgl1-mesa-dri`、`libegl1`、`libxcursor1`、`libxrandr2`、`libxi6`、`libxinerama1`、`libxkbcommon-x11-0`、`libxrender1`、`libxfixes3`。
- `libasound2-dev`：`cpal` 的 ALSA 后端
- `libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev`：eframe/glutin 的 X11/Wayland/OpenGL 构建依赖
- `fonts-noto-cjk`：中文界面字体；如果缺失，应用会尝试 `fc-match`，仍找不到时中文会显示为方块（日志会记录 `fonts: no CJK font found`）
- FFmpeg 可选（视频播放/音频需要）：`ffmpeg`

### Fedora
```bash
sudo dnf install -y gcc pkgconf-pkg-config alsa-lib-devel \
  libX11-devel libxkbcommon-devel wayland-devel mesa-libGL-devel \
  ffmpeg google-noto-sans-cjk-fonts fontconfig
cargo build --release
```

### Arch
```bash
sudo pacman -S --needed base-devel pkgconf alsa-lib libx11 libxkbcommon \
  wayland mesa ffmpeg noto-fonts-cjk fontconfig
cargo build --release
```

## 4. 平台相关代码位置

- `src/platform.rs`：资源管理器/访达定位、壁纸、默认程序、剪贴板、回收站、文件系统根目录、XDG 用户目录
- `src/paths.rs`：`io_path`（仅 Windows 长路径 `\\?\`）、配置/缓存目录、归档虚拟路径（内部 NUL 分隔，展示为 `archive!/inner`，跨平台无歧义）
- `src/fs_scan.rs`：`home_dir`、隐藏/系统文件判断（Windows 属性 / Unix 点文件）
- `src/media/video.rs`：FFmpeg 发现与视频解码；`src/media/audio.rs`：cpal 音频
- `src/archive.rs`：ZIP / 7z / tar 家族读取（`tar`、纯 Rust `flate2`/`bzip2`/`lzma-rust2`，跨平台无 C 构建依赖）；ZIP 文件名 UTF-8/GBK/CP437 解码（`encoding_rs`）
- `src/smb.rs`：SMB/Samba 连接、远程路径/目录/读取/元数据缓存（纯 Rust `smb2`）；`src/secrets.rs`：系统凭据库封装（Windows Credential Manager / macOS Keychain / Linux Secret Service）
- `src/i18n.rs`：界面多语言、系统语言检测（Windows `GetUserDefaultLocaleName` / Unix `LC_ALL` `LANG` / macOS `AppleLocale`）、自定义语言包加载
- `.github/workflows/ci.yml`：Windows/macOS/Ubuntu 三平台 fmt + clippy + test 矩阵

## 5. 验证命令

```bash
# 依赖是否能针对目标平台解析（本机已验证 linux/mac 目标解析通过）
cargo tree --target x86_64-unknown-linux-gnu -e normal --depth 1
cargo tree --target aarch64-apple-darwin -e normal --depth 1

# 在各自平台执行
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

> 交叉编译 `cargo check --target x86_64-unknown-linux-gnu` 在 Windows 主机上会停在 `alsa-sys` 的 pkg-config（缺少 Linux sysroot 的 ALSA 库），这是交叉环境限制；在 Linux 本机或 CI 安装 `libasound2-dev` 即可。
