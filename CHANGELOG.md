# Changelog

## [Unreleased] - 2026-12-22

第一档 FastStone 风格增强功能（不新增依赖，保持现有默认快捷键与滚轮缩放行为）。

### 新增

- 收藏夹：工具栏 `…` 菜单收藏/取消当前本地文件夹，侧栏“收藏”分组与右键取消。
- 查看器信息面板直方图（RGB / 亮度，静态图；大图基于概览统计）。
- 全屏文件信息叠加（默认开启，信息面板打开时隐藏，可在设置关闭）。
- 滚轮行为设置：缩放（默认）/ 翻页（`Ctrl+滚轮` 缩放）。
- 查看器快捷键：`Home/End`、`PgUp/PgDn`、`Alt+←/→` 同级文件夹、`A`/`B`/`L`、`E` 外部编辑器。
- 幻灯片随机顺序与约 220ms 淡入过渡。
- 外部编辑器设置（名称 + 命令 + 参数模板，占位符 `{path}`/`{name}`/`{dir}`），右键菜单与 `E` 快捷键。
- 新建文件夹（`Ctrl+Shift+N`）与应用内复制/剪切/粘贴（`Ctrl+C/X/V`，仅本地，冲突可选择跳过/覆盖/取消）。

### 验证

- 新增设置、收藏夹、直方图、同级文件夹、滚轮阈值、外部编辑器参数模板、文件操作等单元测试；Windows 本机 178 项测试全部通过，`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、release 构建与 GUI 冒烟脚本通过。

## [1.0.0] - 2026-12-21

首个 1.0 正式版，定位于“稳定、边界清晰、可重复发布”的跨平台图片浏览器。

### 功能

- 本地目录浏览、异步扫描、自然/类型/大小/时间排序、多选、右键菜单、递归搜索、目录监听与快速访问。
- 深色查看器：缩放/平移、旋转/翻转、全屏、幻灯片、胶片条、EXIF、大图分块与 LRU 纹理缓存。
- 图片与媒体格式：JPG、PNG、APNG、GIF、BMP、WebP、TIFF、ICO、SVG，以及 FFmpeg 视频与 cpal 音频输出。
- 压缩包：ZIP / 7z / tar 家族、嵌套压缩包、包内图片与 GIF、ZIP 文件名 UTF-8/GBK/CP437 解码。
- 统一远程连接层：SMB、WebDAV、SFTP 共用目录树、缩略图、预览、查看器、GIF/视频缓存与凭据管理。
- 多语言（简体中文 / English / 自定义语言包）、界面字体与字号、主题、便携模式、设置持久化与数据迁移。
- 跨平台发布工作流：Windows x64 签名 EXE + 便携 ZIP、macOS arm64/x64 `.app` ZIP、Linux x64/arm64 ZIP 共 6 种包，并生成 `SHA256SUMS.txt`。

### 安全与稳定性

- SFTP 使用当前用户 `~/.ssh/known_hosts` 校验服务器主机密钥：首次连接按 TOFU 自动记录，已有记录不匹配（包括算法不同）或格式无法校验时拒绝连接，known_hosts 读写失败时 fail closed；支持通配主机模式。
- 远程连接密码继续仅存储在系统凭据库（Windows Credential Manager / macOS Keychain / Linux Secret Service），`settings.json` 不保存明文密码；损坏的 `settings.json` 会备份为 `.json.corrupt` 后回退默认值。
- WebDAV 支持 HTTP/HTTPS、Basic 认证与显式自签名证书放行；SMB/SFTP 采用纯 Rust 客户端；远程文件与 PROPFIND 响应均施加读取上限。
- 视频播放帧缓冲有界，暂停/慢消费者不会持续累积内存；单张图片像素上限收紧至 100MP，嵌套压缩包读取按 128MB 上限提前截断。
- 单元测试覆盖虚拟路径（含 Windows UNC）、归档、缩略图缓存、配置持久化、WebDAV mock 往返与 SFTP known_hosts 行为。

### 已知限制

- 远程连接为只读浏览体验：不支持直接浏览远程压缩包、远程递归搜索/mtime 监听与远程视频流式播放（远程视频需先缓存到本地）。
- Windows 发布包使用自签名发布者证书，其他电脑可能显示未知发布者/SmartScreen 警告；macOS `.app` 为 ad-hoc 签名，可能触发 Gatekeeper 提示。
- 视频/音频播放需要系统安装 FFmpeg；未安装时不影响图片、GIF、压缩包和远程图片浏览。
- 音频输出在无可用设备时静默降级。
- 暂不支持 HEIC/AVIF/RAW、压缩包内视频、图片对比/批处理导出、文件拖出/文件关联/安装包与完整无障碍/UI 自动化。
