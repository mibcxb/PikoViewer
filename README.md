# rImageViewer

基于 Rust + egui 的桌面图片浏览器，支持目录/缩略图浏览、单图查看、GIF、视频（FFmpeg）以及 zip/7z 压缩包内浏览。

## 构建与运行

```powershell
# 开发构建
cargo build

# 发布构建（LTO）
cargo build --release

# 运行，指定起始目录
cargo run --release -- "D:\Pictures"

# 启用调试日志（%TEMP%/rImageViewer_debug.log）
cargo run --release -- --debug "D:\Pictures"
```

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
rImageViewer.exe --smoke-screenshot out-browse.png "D:\Pictures"

# 150% 缩放（窗口同比放大，模拟 150% DPI）
rImageViewer.exe --smoke-screenshot out-150.png --smoke-scale 1.5 "D:\Pictures"

# 打开目录中第一张图
rImageViewer.exe --smoke-screenshot out-single.png --smoke-single "D:\Pictures"

# 进入第一个压缩包
rImageViewer.exe --smoke-screenshot out-archive.png --smoke-archive "D:\Pictures"
```

## 视频支持

视频播放与缩略图依赖系统 FFmpeg：

- 将 `ffmpeg.exe`、`ffprobe.exe` 放入 `PATH`，或
- 设置环境变量 `FFMPEG_DIR` 指向包含 `bin/ffmpeg.exe`、`bin/ffprobe.exe` 的目录。

没有 FFmpeg 时，图片与压缩包功能不受影响，视频区域会显示不可用。

## 目录结构

```
src/
  main.rs        入口与 UI 编排
  paths.rs       压缩包虚拟路径（archive!/inner）
  model.rs       排序/网格/worker 消息
  archive.rs     zip/7z 读取与目录列举
  decode.rs      缩略图/预览/全图解码
  thumbnail.rs   SQLite 缩略图缓存与 worker
  media/         扩展名识别、GIF、FFmpeg 视频
  ui/            字体、主题、图标
```

## 当前阶段

M0（工程基线）：模块拆分、纯函数测试、egui 0.38 升级、设计 token 基座。  
后续阶段见 `docs/rImageViewer-revamp-plan.md`。

## 调试

- `--debug` 写入 `%TEMP%/rImageViewer_debug.log`。
- worker 线程 panic 始终记录。
