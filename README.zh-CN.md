<p align="center">
  <img src="assets/branding/logo-256.png" width="112" alt="微图 PikoViewer logo">
</p>

<h1 align="center">微图 PikoViewer</h1>

<p align="center">
  <a href="README.md">English</a> · <strong>简体中文</strong>
</p>

<p align="center">
  <a href="https://apps.mibcxb.org/PikoViewer/">主页</a> · <a href="https://apps.mibcxb.org/">应用站</a> · <a href="https://apps.mibcxb.org/donate/">支持项目</a> · <a href="https://github.com/mibcxb/PikoViewer">GitHub</a> · <a href="https://github.com/mibcxb/PikoViewer/releases">发布版</a>
</p>

<p align="center">基于 Rust + egui 的极简跨平台图片浏览器：支持本地目录、压缩包与远程共享（SMB/Samba、WebDAV、SFTP）浏览，在专注的深色画布中查看图片、GIF 与视频。</p>

## 品牌与图标

<p align="center">
  <img src="assets/branding/logo-preview.png" width="760" alt="PikoViewer brand preview">
</p>

- **标志**：小写 **p** 里住着一只圆耳小动物“小 P 鼠兔（Pika）”，同时构成镜头/取景器；琥珀色鼻尖也是“微光/像素点”。
- **配色**：**暮色莓果**渐变（`#321533 → #8B2B5B → #D95F6A`）+ **奶油白**（`#FFF7ED`）+ **桃色耳内**（`#F4B8A4`）+ **蜜糖橙**鼻尖（`#FFD166`）。
- **资源**：`assets/branding/logo-mark.svg`（内嵌到应用，用于窗口/任务栏图标与关于页）、`logo-512.png`、`logo-256.png`、`logo-preview.png`，以及 Windows 可执行文件图标 `pikoviewer.ico`。
- **界面语言**：内置简体中文（`zh-CN`）与英文（`en`），首次启动跟随系统语言，可在设置中切换；支持自定义语言包。

## 功能概览

### 浏览

- 本地磁盘目录树 + 快速访问（图片 / 桌面 / 下载 / 主目录），目录树异步懒加载，树下预览面板。
- 异步扫描；名称自然排序 / 降序 / 类型 / 大小 / 时间排序，文件夹优先；递归搜索防抖与取消。
- 网格尺寸三档（小 / 中 / 大）、多选（Ctrl / Shift / Ctrl+A）、右键菜单、拖入文件/文件夹、隐藏不支持文件计数并可一键显示。
- 收藏夹：工具栏 `…` 菜单可收藏/取消收藏当前本地文件夹；侧栏“收藏”分组单击跳转，右键可取消收藏。
- 本地文件整理：新建文件夹（`Ctrl+Shift+N` 或 `…` 菜单）；应用内复制/剪切/粘贴（`Ctrl+C/X/V`，仅本地文件/文件夹，粘贴到当前文件夹，同名冲突可选择跳过/覆盖/取消）。
- 批量重命名：右键/`…` 菜单或多选后按 `F2` 打开；模板支持 `{name}`、`{n}` 与补零 `{n:N}`，保留原扩展名；实时预览，跨平台非法/保留文件名校验，两阶段临时名处理交换/循环与失败回滚。
- 浅色 / 深色 / 跟随系统主题；内置 Sarasa Gothic SC 子集（OFL 1.1）让中英文更清晰，界面字号可调（85%–150%，默认 110%）；配置与 SQLite 缩略图缓存按平台规范存放。

### 查看器

- 深色画布：光标锚点缩放、拖拽平移、双击适应 / 1:1、旋转（R / L）、翻转（H/V）、全屏（F/F11）、幻灯片（空格）、信息/EXIF（I）。
- 信息面板显示 RGB / 亮度直方图（静态图）；全屏时可显示文件信息叠加（默认开启，打开信息面板时自动隐藏）；幻灯片支持随机顺序与淡入过渡。
- 滚轮行为可在设置中切换：默认缩放，或翻页（`Ctrl+滚轮` 缩放）；快捷键支持 `Home/End`、`PgUp/PgDn`、`Alt+←/→` 同级文件夹、`A` 实际大小、`B` 适应窗口、`L` 逆时针旋转、`E` 用外部编辑器打开。
- 外部编辑器：设置页可添加多个“名称 + 命令 + 参数模板”（占位符 `{path}` `{name}` `{dir}`，留空自动传入文件路径），查看器按 `E` 用第一个，右键菜单可选用任意已配置编辑器打开本地文件。
- 多图对比：选中 2–4 张静态图片后按 `P`、右键或 `…` 菜单进入，2 列网格展示 900px 预览，支持共享缩放/平移与失败占位。
- 放大镜与选区缩放：静态图片适应窗口时按住左键显示约 2.5× 源像素的放大镜；`Ctrl/Cmd+拖拽` 框选区域放大。
- 导出与调整尺寸：查看器 `导出` 菜单/`S` 或右键 `另存为…`/`调整尺寸…`，支持 JPEG（质量）/PNG/BMP/TIFF、应用当前旋转/翻转、按像素等比缩放与重采样滤镜；只写像素不保留元数据，永不覆盖源文件，覆盖其他目标需二次确认。
- 裁剪：查看器 `X` 或导出菜单进入裁剪模式，支持自由/1:1/4:3/3:2/16:9，框选后 `裁剪并保存…` 联动导出对话框；裁剪坐标基于当前显示方向（含旋转/翻转）。
- 联系表：右键/`…` 菜单 `导出联系表…`，白底 JPEG/PNG 单张图片，可配置列数、缩略图宽度、间距和是否显示文件名（内嵌字体；字体子集缺少的生僻字可能跳过不显示）。
- 顶部固定胶片条、底部固定工具栏；缩略图虚拟化；EXIF 方向校正；解码失败可重试。
- 大图使用概览纹理 + 按需 1024px 瓦片与 LRU 纹理缓存；分块大图的放大镜与选区缩放采样概览纹理，清晰度受概览分辨率限制。
- 格式：JPG、PNG、APNG（首帧提示）、GIF、BMP、WebP（动态提示）、TIFF（多页提示）、ICO、SVG（resvg），以及 FFmpeg 视频。
- GIF 动画复用查看器画布，支持缩放/平移/旋转/翻转。
- 视频：FFmpeg 视频帧 + cpal PCM 音频输出，播放/暂停、Seek、静音与音量持久化；音频时钟驱动视频节奏，无音频时回退墙钟。
- 压缩包：浏览 ZIP / 7z 与 tar 家族（`.tar`、`.tar.gz`/`.tgz`、`.tar.bz2`/`.tbz2`、`.tar.xz`/`.txz`）条目、嵌套压缩包、复制包内图片、压缩包内 GIF 播放；ZIP 文件名支持 UTF-8 / GBK / CP437 解码；读取有大小上限；损坏/加密包给出明确错误。归档虚拟路径使用无歧义的内部编码（界面显示为 `archive!/inner`），文件名或包内条目含 `!/` 时不再误解析。

### 远程连接（SMB / WebDAV / SFTP）

- 统一远程层（`src/remote.rs`）负责分发目录列举、元数据、文件读取、本地缓存与路径解析；每条已保存/已连接的路径都是与“此电脑”并列的独立树根，不嵌套在分组中。未连接的树根也会显示，点击后会后台自动连接并进入。
- 设置页提供协议选择以添加多个路径：**SMB**（主机、共享、可选子目录、访客/匿名或域/用户名/密码）、**WebDAV**（HTTP/HTTPS 地址、可选子目录、可选用户名/密码、支持匿名、可显式允许自签名 TLS 证书）、**SFTP**（主机、端口、远程目录、用户名、密码或私钥文件；加密私钥口令复用密码字段）。
- 已连接 / 已保存路径管理：连接、断开、删除（删除已连接路径会先断开）。
- 远程浏览：目录树懒加载、排序、缩略图、预览面板、全图/分块查看、旋转/翻转、EXIF/尺寸信息、GIF 播放、复制图片/路径。
- 远程视频按需下载到本地缓存后交给 FFmpeg 播放。
- 已保存密码通过 `keyring` 写入系统凭据库（Windows 凭据管理器 / macOS 钥匙串 / Linux Secret Service），`settings.json` 仅保存 `password_saved` 标记；删除已保存路径时会同时删除对应密码。旧版 `settings.json` 中的明文密码会在启动时自动迁移到系统凭据库。
- 限制：远程协议暂不支持直接浏览远程压缩包；远程目录不启用递归搜索与 mtime 自动监听；系统凭据库与当前用户/机器绑定，便携目录复制到其他机器后需重新输入密码。SFTP 使用当前用户 `~/.ssh/known_hosts` 校验主机密钥（首次连接按 TOFU 自动记录）；已有记录与服务器密钥不一致（包括算法不同）时会拒绝连接。便携模式仍使用用户主目录下的 known_hosts；WebDAV 使用明文 HTTP 时凭据不会被加密，建议使用 HTTPS。

### 多语言与便携模式

- 内置界面语言：**简体中文（`zh-CN`）** 与 **English（`en`）**。首次启动跟随系统区域设置（Windows 使用 `GetUserDefaultLocaleName`，Unix 读取 `LC_ALL` / `LANG`，macOS 回退读取 `AppleLocale`）；可在“设置 → 外观与浏览”中切换语言或选择“跟随系统语言”。
- **自定义语言包**：将 JSON 文件放入 `<数据目录>/lang/`（可在设置中点击“打开语言目录”），格式与 winapp-updater 一致：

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

缺失条目先回退到 `base`（默认 `en`），再回退到中文源字符串。语言包在启动时加载；单文件上限 256 KB、最多 4,000 条。egui 对从右到左（RTL）排版支持有限。
- **便携 / 免安装模式**：PikoViewer 本身就是单可执行文件，无需安装程序。标准模式将数据保存在平台应用数据目录；如需完全便携，在 `PikoViewer.exe` 同目录放置一个空的 `portable.flag` 文件（例如随发布压缩包一起解压）：配置文件保存到 `<exe 所在目录>/data/settings.json`，缓存保存到 `<exe 所在目录>/data/cache/`（缩略图数据库、远程下载缓存），语言包放到 `<exe 所在目录>/data/lang/`。整个文件夹（以及可选的 FFmpeg）可直接拷贝到 U 盘使用，不写注册表，也不修改系统其他位置。便携模式下设置页“缓存与数据”会显示“便携模式”和实际数据路径。

### 设置与持久化

- 独立设置页（非弹出框）：界面语言、界面字体（内置 Sarasa 子集 / 系统默认 / 数据目录 `fonts/` 下的 `.ttf` 或 `.otf` 自定义字体，即时生效）、界面字号（85%–150%，默认 110%，即时生效）、主题、网格尺寸、预览面板、不支持文件、默认排序、递归搜索、恢复上次文件夹、删除前确认、胶片条显隐、全屏信息叠加、滚轮行为、幻灯片间隔与随机顺序、视频音量/静音、外部编辑器管理、远程连接管理、清空缩略图缓存、显示配置/缓存路径、运行模式（标准 / 便携）与语言/字体目录入口。
- 自定义字体从 `<配置目录>/fonts/` 读取（标准模式如 Windows `%APPDATA%\PikoViewer\fonts\`；便携模式为 `<exe 所在目录>/data/fonts/`）。自定义字体缺失或损坏时保留原选择、回退内置子集并在设置页提示；缺字时按“自定义 → 内置子集 → 系统 CJK”回退。
- 设置修改后 2 秒内去抖落盘，正常退出也会保存；窗口尺寸/位置会恢复，并在支持的平台 clamp 到虚拟桌面范围内。
- 数据目录：Windows `%APPDATA%\PikoViewer`；macOS `~/Library/Application Support/PikoViewer` 与 `~/Library/Caches/PikoViewer`；Linux `$XDG_CONFIG_HOME/PikoViewer`（默认 `~/.config`）与 `$XDG_CACHE_HOME/PikoViewer`（默认 `~/.cache`）。首次启动会自动迁移旧 `rImageViewer` 目录的数据。便携模式下改为 `<exe 所在目录>/data` 与 `<exe 所在目录>/data/cache`。

## 构建与运行

前置条件：Rust **1.95+**（edition 2024；实测 1.97.1–1.100.1）以及 [docs/CROSS_PLATFORM.md](docs/CROSS_PLATFORM.md) 中列出的平台依赖。FFmpeg 为可选依赖，只有视频/音频需要；各平台详细编译、冒烟和排错说明见 [docs/CROSS_PLATFORM.md §3](docs/CROSS_PLATFORM.md)。

```bash
# 安装 Rust stable（如尚未安装；Windows 可运行 rustup-init.exe）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
source "$HOME/.cargo/env"
rustup component add rustfmt clippy

# 开发构建 / 发布构建（LTO）
cargo build
cargo build --release

# 运行，指定起始目录
cargo run --release -- "D:/Pictures"

# 启用调试日志（Windows 下为 %TEMP%/PikoViewer_debug.log）
cargo run --release -- --debug "D:/Pictures"
```

各平台前置条件速览：

- **Windows（MSVC，已验证）**：安装 Visual Studio Build Tools 的“使用 C++ 的桌面开发”（提供 MSVC 链接器与 Windows SDK）；`rustup default stable-x86_64-pc-windows-msvc`；产物 `target\release\PikoViewer.exe`。
- **macOS（Apple Silicon 已验证）**：`xcode-select --install`；若 `coreaudio-sys` 找不到 libclang，执行 `brew install llvm` 并设置 `LIBCLANG_PATH="$(brew --prefix llvm)/lib"`；产物 `target/release/PikoViewer`。
- **Linux（Ubuntu 24.04 x86_64 已验证）**：`sudo apt-get install -y build-essential pkg-config libasound2-dev libx11-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev libfontconfig1-dev fontconfig fonts-noto-cjk`；产物 `target/release/PikoViewer`。Fedora / Arch 命令及无头 Xvfb 冒烟步骤见 [docs/CROSS_PLATFORM.md](docs/CROSS_PLATFORM.md)。

发布产物为单个可执行文件（Windows `target\release\PikoViewer.exe`，macOS/Linux `target/release/PikoViewer`）。FFmpeg 仅在运行视频/音频时可选使用。

### 发布下载文件

**发布状态（2026-12-30）：** 包版本号为 `1.0.0`，但 `v1.0.0` git tag 与 GitHub Release 尚未发布（待所有者授权；GitHub Releases 页面当前没有任何 Release）。`https://apps.mibcxb.org/PikoViewer/` 下载页当前提供 2026-12-23 上传的 1.0.0 命名产物，由 `scripts/deploy-download.ps1` 独立上传，并不对应已发布的 GitHub Release；其余发布步骤仍以 `docs/RELEASE_CHECKLIST.md` 中的待办为准。

网页统一放在 `apps.mibcxb.org` 项目维护；本仓库只负责上传发布程序和许可/声明文件：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\deploy-download.ps1
```

脚本会把发布可执行文件、`THIRD_PARTY_NOTICES.md`、`THIRD_PARTY_LICENSES.txt`、`LICENSE` 与 `NOTICE` 上传到 `/opt/winapp-updater/build/public/PikoViewer/download/`（线上路径 `https://apps.mibcxb.org/PikoViewer/download/`）。未传 `-PortableZipPath` 时会自动上传最新的 `target/release/PikoViewer-*-portable.zip`，同时自动识别最新的 `PikoViewer-*-macos-arm64.zip`、`PikoViewer-*-macos-x64.zip`（可用 `-MacArm64ZipPath` / `-MacX64ZipPath` 指定）以及 `PikoViewer-*-linux-x64.zip`、`PikoViewer-*-linux-arm64.zip`（可用 `-LinuxX64ZipPath` / `-LinuxArm64ZipPath` 指定）；传 `-DryRun` 只打印文件大小与 SHA-256 而不上传。正式上传后，脚本会更新 `apps.mibcxb.org` 项目里的 `PikoViewer/release.json` 并重新生成 `PikoViewer/index.html`（`-UpdateSiteOnly` 只同步元数据不上传，`-SkipSiteUpdate` 跳过同步）。脚本不会上传 HTML 页面，页面由 apps 项目的 `scripts/deploy-pages.ps1` 发布。

### 视频支持

将 `ffmpeg` / `ffprobe`（Windows 为 `ffmpeg.exe` / `ffprobe.exe`）放入 `PATH`，或设置环境变量 `FFMPEG_DIR` 指向包含 `bin/ffmpeg[.exe]` 与 `bin/ffprobe[.exe]` 的目录。没有 FFmpeg 时图片与压缩包功能不受影响，视频区域会提示不可用；有 FFmpeg 但无可用音频输出设备时视频仍可静音播放。

## 测试与检查

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

仓库包含 Windows / macOS / Ubuntu 三平台 GitHub Actions CI 矩阵（`.github/workflows/ci.yml`）；Linux job 还会生成 LLVM 覆盖率报告。Windows、macOS（Apple Silicon）与 Ubuntu 24.04 x86_64 均已在真实机器完成构建、测试与截图冒烟验证（Linux 在 Xvfb + 软件 OpenGL 下完成）。

发布工作流（`.github/workflows/release.yml`）在推送 `v*` tag 或手动 `workflow_dispatch` 时构建 6 种包：Windows x64 签名可执行文件与便携 ZIP、macOS arm64/x64 的 `PikoViewer.app`（ad-hoc 签名）ZIP、Linux x64/arm64 ZIP，并生成 `SHA256SUMS.txt`。手动触发默认只构建产物，勾选 `publish_release` 才创建 GitHub Release；tag 推送会自动发布。GitHub Release 以触发提交创建（`--target`）；若 Release 已存在，默认失败退出，只有手动触发时显式将 `allow_overwrite_release` 设为 `true` 才允许替换已有资产；该覆盖路径仅通过 `gh release upload --clobber` 替换现有 Release 的资产，不修改 Release 的 tag target 与 release notes。Windows 签名使用仓库 Secrets `WINDOWS_CERT_PFX_BASE64` 与 `WINDOWS_CERT_PASSWORD`，并通过公开的仓库 Variable `WINDOWS_CERT_THUMBPRINT` 钉扎预期签名证书指纹（Variable 缺失、格式非法或与导入证书不匹配时工作流直接失败）。

**Windows 签名状态（过渡方案）：** Windows 可执行文件当前使用自签发布者证书签名，并以 `-AllowSelfSigned` 校验，因此 Windows 默认不信任该证书，其他电脑可能显示未知发布者 / SmartScreen 警告。计划通过仓库 Variable 钉扎指纹与后续公开 CA 证书及严格证书链/时间戳校验（P1b，待所有者决策）演进；在完成前不宣称已被系统信任。

### 截图冒烟（开发用）

应用会等待扫描/缩略图/解码稳定后保存截图并退出：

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

其他参数：`--smoke-scale <f32>`（如 `1.5` 模拟 DPI）、`--smoke-width <px>` / `--smoke-height <px>`（响应式窗口尺寸检查）、`--smoke-help`、`--smoke-select-first`、`--smoke-flip-v`、`--smoke-batch-rename`、`--smoke-compare`、`--smoke-crop`、`--smoke-export`、`--smoke-contact-sheet`、`--debug`。

## 目录结构

```text
src/
  main.rs        入口、UI 编排与 worker 调度
  paths.rs       压缩包虚拟路径、本地/远程统一文件接口、应用数据目录与迁移
  remote.rs      远程文件系统统一抽象、连接枚举与共享缓存
  smb.rs         SMB/Samba 客户端（smb2）、连接/根路径管理与远程缓存
  webdav.rs      WebDAV 客户端（PROPFIND/GET）、URL/路径映射与缓存
  sftp.rs        SFTP 客户端（russh/russh-sftp）、连接会话与路径映射
  secrets.rs     已保存远程密码的系统凭据库封装
  model.rs       排序/网格类型与 worker 消息
  archive.rs     zip / 7z / tar 家族读取与目录列举
  decode.rs      缩略图/预览/全图解码、尺寸限制、SVG 渲染、EXIF
  thumbnail.rs   SQLite 缩略图缓存与解码 worker
  tile.rs        大图分块服务（概览 + 1024px LRU 瓦片）
  config.rs      设置持久化（窗口、主题、视频、远程已保存路径、语言）
  i18n.rs        运行时多语言、系统语言检测、自定义语言包
  platform.rs    回收站、剪贴板、壁纸、默认程序、外部编辑器、虚拟桌面范围
  file_ops.rs    本地新建文件夹、粘贴计划与复制/移动执行
  batch_rename.rs 批量重命名模板、校验与两阶段执行
  export.rs      导出变换/裁剪/缩放/编码、安全写入与 worker
  contact_sheet.rs 联系表布局、字体绘制与任务执行
  fs_scan.rs     异步扫描、搜索、排序
  media/         媒体扩展名识别、GIF、FFmpeg 视频、cpal 音频
  ui/            字体/主题/图标；viewer.rs、browse.rs、tree.rs、settings.rs
assets/
  icons/         内嵌 SVG 界面图标
  branding/      PikoViewer logo 源文件、PNG 导出、ICO 与预览图
locales/         内置界面语言数据（en.json）
docs/            跨平台说明与历史设计文档
scripts/         许可/字体工具与下载文件部署脚本
```

## 已知限制

- 压缩包内暂不支持视频播放；加密压缩包会被拒绝。压缩包内 GIF 已支持播放。
- 压缩后的 tar（`.tar.gz`、`.tar.bz2`、`.tar.xz`）不支持随机访问：列目录或读取条目需要从头流式解压扫描。
- 7z 固实块目前仅缓存最近解码的一个条目，其他条目仍从块首解压。
- 暂不支持 HEIC / AVIF / RAW。
- 收藏夹、新建文件夹、应用内复制/剪切/粘贴、外部编辑器与同级文件夹跳转仅支持本地路径；应用内文件剪贴板仅保存在本次会话，不写入系统文件剪贴板；直方图仅对静态图片显示（大图基于概览图统计）。
- SMB/WebDAV/SFTP 暂不支持远程压缩包、远程递归搜索/自动监听；远程视频需先下载到缓存再播放。SFTP 主机密钥使用当前用户 `~/.ssh/known_hosts` 校验（首次连接按 TOFU 记录，密钥不匹配时拒绝连接）。Linux 缺少 Secret Service 守护进程（如部分精简窗口管理器）时无法保存远程密码。
- 内置界面翻译覆盖简体中文与英文，其他语言需通过自定义语言包扩展；从右到左（RTL）排版支持不完整。macOS arm64 与 Linux x86_64 已在真实机器完成冒烟验证（Linux 为 Xvfb 无头验证）；各系统真实桌面下的剪贴板/壁纸/输入法以及真实远程服务器仍需手动验证。
- Windows 发布用可执行文件当前使用自签发布者证书签名并以 `-AllowSelfSigned` 校验，属过渡方案；证书未被 Windows 系统信任，其他电脑可能显示未知发布者 / SmartScreen 警告。公开 CA 签名与更严格校验（P1b）待所有者决策。

## 调试

- `--debug` 写入 `%TEMP%/PikoViewer_debug.log`（其他平台为系统临时目录）。
- worker 线程 panic 始终记录，不受 `--debug` 控制。

## 开源许可与三方合规

PikoViewer 采用 **Apache License 2.0** 开源（见 [LICENSE](LICENSE) 与 [NOTICE](NOTICE)）。

第三方 Rust crate 清单见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)，完整的许可与声明原文汇总在 [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt)。

- `THIRD_PARTY_NOTICES.md` 覆盖 `Cargo.lock` 解析出的全部 **670** 个三方包（包括构建、开发及跨平台依赖），不含本包 `pikoviewer` 自身（`Cargo.lock` 共 671 个包，含本包），并逐项列出声明的许可与 PikoViewer 选择的许可。
- 对于提供多个许可选项（`OR`）的 crate，PikoViewer 选择宽松许可（MIT / Apache-2.0 / BSD / BSL / ISC / Zlib / bzip2-1.0.6），不选择 GPL/LGPL 选项。
- 内嵌的 `epaint_default_fonts` 字体保留 OFL-1.1 与 Ubuntu Font Licence 声明；内置界面字体是 Sarasa Gothic SC Regular 的 OFL-1.1 子集（内部改名为 `PikoViewer UI`，覆盖 GB2312 与当前界面文案，生僻字回退系统 CJK 字体）。其他额外 notice 文件（如 `cfg_aliases`、`crossbeam-channel`、`normpath`）均包含在许可文本汇总中。
- **FFmpeg / ffprobe** 是可选外部程序，不随应用打包也不链接进二进制，由用户按自身许可单独安装。
- SQLite（通过 `rusqlite` / `libsqlite3-sys` 的 bundled 特性）属于公有领域，Rust 绑定为 MIT 许可。
- 更新依赖后可用以下命令重新生成声明：

```bash
python scripts/generate_third_party_notices.py
```

重新生成内置 Sarasa 子集字体（需要 `fonttools`）：

```bash
python scripts/subset_sarasa_font.py assets/fonts/SarasaGothicSC-Regular.ttf assets/fonts/SarasaGothicSC-Regular-Subset.ttf
```

发布二进制版本时，请随可执行文件一并附带 `LICENSE`、`NOTICE`、`THIRD_PARTY_NOTICES.md` 与 `THIRD_PARTY_LICENSES.txt`。

## 支持项目

如果这个工具帮到了你，可以自愿通过微信、支付宝或 PayPal 支持维护。捐赠不会解锁功能，也不影响使用。

<https://apps.mibcxb.org/donate/>
