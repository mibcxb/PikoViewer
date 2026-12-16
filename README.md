<p align="center">
  <img src="assets/branding/logo-256.png" width="112" alt="微图 PikoViewer logo">
</p>

<h1 align="center">微图 PikoViewer</h1>

<p align="center">基于 Rust + egui 的极简跨平台图片浏览器，支持目录/缩略图浏览、单图查看、GIF、视频（FFmpeg）、zip/7z 压缩包内浏览以及 SMB/Samba 远程共享浏览。</p>

## 品牌与图标

<p align="center">
  <img src="assets/branding/logo-preview.png" width="760" alt="PikoViewer brand preview">
</p>

- 标志：小写 **p** 里住着一只圆耳小动物“小 P 鼠兔（Pika）”，同时构成镜头/取景器；琥珀色鼻尖也是“微光/像素点”。
- 配色：**暮色莓果**渐变（`#321533 → #8B2B5B → #D95F6A`）+ **奶油白**（`#FFF7ED`）+ **桃色耳内**（`#F4B8A4`）+ **蜜糖橙**鼻尖（`#FFD166`）。图片浏览类应用集中在浅蓝/绿/橙，紫色与莓果渐变较少见，同时带一点晚霞与胶片的温暖感。
- 源文件：`assets/branding/logo-mark.svg`（内嵌到应用，用于窗口/任务栏图标与关于页）。
- 栅格资源：`logo-512.png`、`logo-256.png`、`logo-preview.png`；Windows 可执行文件图标：`pikoviewer.ico`。

## 构建与运行

```powershell
# 开发构建
cargo build

# 发布构建（LTO）
cargo build --release

# 运行，指定起始目录
cargo run --release -- "D:\Pictures"

# 启用调试日志（%TEMP%/PikoViewer_debug.log）
cargo run --release -- --debug "D:\Pictures"
```

## 跨平台（Windows / macOS / Linux）

三平台依赖已对齐，核心代码使用跨平台 crate；平台差异集中在 src/platform.rs、src/paths.rs、src/fs_scan.rs、FFmpeg 查找以及 encoding_rs ZIP 文件名解码。图标已编译期嵌入，配置/缓存目录按平台规范存放，Linux 支持 XDG 用户目录与中文字体探测，macOS/Linux 支持访达/文件管理器定位和壁纸设置尝试。

详细构建依赖（Ubuntu/macOS/Fedora/Arch 包列表）、平台限制与验证方法见 docs/CROSS_PLATFORM.md；仓库包含 Windows/macOS/Ubuntu 三平台 GitHub Actions CI（.github/workflows/ci.yml）。

## 测试与检查

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 截图冒烟（开发用）

用于验证真实渲染（会等待缩略图/解码完成后再截图并退出）：

```powershell
# 浏览页，100%
PikoViewer.exe --smoke-screenshot out-browse.png "D:\Pictures"

# 150% 缩放（窗口同比放大，模拟 150% DPI）
PikoViewer.exe --smoke-screenshot out-150.png --smoke-scale 1.5 "D:\Pictures"

# 打开目录中第一张图
PikoViewer.exe --smoke-screenshot out-single.png --smoke-single "D:\Pictures"

# 指定放大倍数（用于大图分块加载回归，例如 6 倍适应缩放）
PikoViewer.exe --smoke-screenshot out-large.png --smoke-single --smoke-zoom 6 "D:\Pictures"

# 大图分块 + 旋转/翻转回归（旋转 0..3 个 90°，可组合 --smoke-flip-h / --smoke-flip-v）
PikoViewer.exe --smoke-screenshot out-large-rot.png --smoke-single --smoke-zoom 6 --smoke-rotate 1 --smoke-flip-h "D:\Pictures"

# 进入第一个压缩包
PikoViewer.exe --smoke-screenshot out-archive.png --smoke-archive "D:\Pictures"

# 设置页（滚动到 SMB 共享区域）
PikoViewer.exe --smoke-screenshot out-settings-smb.png --smoke-settings-smb "D:\Pictures"
```

## 视频支持

视频播放与缩略图依赖系统 FFmpeg：

- 将 `ffmpeg.exe`、`ffprobe.exe` 放入 `PATH`，或
- 设置环境变量 `FFMPEG_DIR` 指向包含 `bin/ffmpeg.exe`、`bin/ffprobe.exe` 的目录。

没有 FFmpeg 时，图片与压缩包功能不受影响，视频区域会显示不可用。有 FFmpeg 但系统没有可用音频输出设备时，视频仍可静音播放。

## 目录结构

```
src/
  main.rs        入口与 UI 编排
  paths.rs       压缩包虚拟路径（archive!/inner）、本地/SMB 统一文件接口、应用数据目录迁移
  smb.rs         SMB/Samba 客户端（smb2 纯 Rust）、连接管理、远程目录/读取/元数据缓存
  model.rs       排序/网格/worker 消息
  archive.rs     zip/7z 读取与目录列举
  decode.rs      缩略图/预览/全图解码（解压前尺寸校验、解码限制、SVG 渲染）
  thumbnail.rs   SQLite 缩略图缓存与 worker
  tile.rs        大图分块加载：概览纹理 + 1024px 按需瓦片 + LRU 纹理解码服务
  config.rs      设置持久化（窗口尺寸/位置、主题、视频、SMB 已保存连接）
  platform.rs    回收站、剪贴板、壁纸、虚拟桌面范围
  fs_scan.rs     异步扫描、搜索、排序
  media/         扩展名识别、GIF、FFmpeg 视频与 cpal 音频输出
  ui/            字体、主题、图标；viewer.rs 查看器、browse.rs 浏览/工具栏/网格、tree.rs 目录树、settings.rs 设置页
```

## 功能概览

- 浏览：异步扫描、目录树异步加载、浅色/深色/跟随系统主题切换、缩略图 SQLite 缓存（按 DPI 分档 224/336/448）、自然排序 / 降序 / 文件夹优先 / 类型排序、递归搜索防抖与取消、隐藏不支持文件计数并可一键显示。
- 查看：深色画布、顶部固定胶片条、底部固定工具栏、光标锚点缩放、拖拽平移、旋转/翻转、全屏、幻灯片、EXIF 信息、大图分块按需加载（概览纹理 + 1024px tiles）；GIF 与视频支持同样的缩放/平移并复用纹理；视频支持音频输出（cpal + FFmpeg PCM）、静音与音量调节；解码失败可重试；多页 TIFF、动态 WebP/APNG 会提示当前仅显示首帧（APNG 扩展名可直接打开）。
- 压缩包：zip/7z 浏览、嵌套压缩包、包内图片复制；损坏/加密包明确报错；7z 固实块目前仅缓存最近一个条目，不同条目仍从块首解压；zip 文件名优先 UTF-8（带标志或未带标志但内容为合法 UTF-8），旧式中文包在 Windows 下按 GBK 解码，其余回退 CP437；重名条目按目录项去重并读取首个匹配条目。
- 格式：支持 JPG/PNG/APNG/GIF/BMP/WebP/TIFF/ICO/SVG（SVG 用 resvg 栅格化），以及 FFmpeg 视频。
- SMB/Samba：设置页管理多个路径（主机、共享、可选子目录、访客或域/账号/密码），每条路径独立保存/连接/断开/删除；每条路径作为目录树根节点与“此电脑”并列显示，未连接时点击根节点自动连接；支持远程缩略图、预览、全图查看、旋转/翻转、信息/EXIF、GIF 播放、复制图片/路径，以及下载缓存后播放远程视频。
- 状态：窗口尺寸/位置持久化并在启动时 clamp 到虚拟桌面范围内，设置每 2 秒有变更时落盘，正常退出也会保存。

## 当前阶段

已完成 M0–M4、P0 清单 T-01..T-15 以及 SMB/Samba 远程浏览；后续体验项见 `docs/revamp-todo.md` 和 `docs/pikoviewer-revamp-plan.md`。

## 调试

- `--debug` 写入 `%TEMP%/PikoViewer_debug.log`。
- worker 线程 panic 始终记录。
