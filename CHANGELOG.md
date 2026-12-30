# Changelog

## [Unreleased]

### 发布流程与签名准备（P1a）

- Windows 签名流程改用公开仓库 Variable `WINDOWS_CERT_THUMBPRINT`（40 位 SHA-1 指纹）钉扎预期证书；Variable 缺失、格式非法或与导入证书不匹配时直接失败，签名与验签步骤均以该 Variable 值作为 `-Thumbprint`，不再从 `GITHUB_ENV` 回填指纹。签名仍为自签过渡态（`-AllowSelfSigned` 行为未变，P1b 待决策）。
- 新增 `scripts/test-verify-windows-signatures.ps1`（未签名、篡改、无时间戳、错误指纹、缺少指纹失败；有效时间戳自签样本通过），并接入 `ci.yml` 的 Windows job。
- `release.yml` 创建 GitHub Release 时使用 `--target "$GITHUB_SHA"`；已存在的 Release 默认失败，不再无条件 `--clobber`，仅当 `workflow_dispatch` 显式设置 `allow_overwrite_release=true` 时才允许覆盖资产。发布逻辑抽至 `scripts/publish-release.sh`，并配有 stub `gh` 自测 `scripts/test-publish-release.sh`。
- 敏感文件检查补充 PGP 私钥块头与 RFC4716 SSH2 私钥头检测，公钥豁免收窄为显式 `id_rsa.pub`/`id_ed25519.pub`/`id_ecdsa.pub`/`id_dsa.pub`（`.gitignore` 与检测脚本一致）。
- `scripts/publish-release.sh` 仅将明确的 404 / release not found 视为 Release 不存在；其他 `gh release view` 错误（超时、5xx、权限、限流等）输出诊断并 fail-closed。发布前校验 `dist/` 恰好包含 5 个平台 zip 及 `SHA256SUMS.txt`、4 个声明文件；`allow_overwrite_release=true` 仅替换现有 Release 资产，不修改 tag target 与 release notes。

## [1.0.0] - 2026-12-21

首个 1.0 正式版，定位于“稳定、边界清晰、可重复发布”的跨平台图片浏览器。（条目起始日期为 2026-12-21；后续 1.0.0 功能与修复于 2026-12-22 至 2026-12-23 并入，本文档于 2026-12-30 发布前复核更新；下载页现有的 1.0.0 命名产物上传于 2026-12-23，`v1.0.0` tag 与 GitHub Release 尚未发布，状态见 `docs/RELEASE_CHECKLIST.md`。）

### 功能

- 本地目录浏览、异步扫描、自然/类型/大小/时间排序、多选、右键菜单、递归搜索、目录监听与快速访问。
- 深色查看器：缩放/平移、旋转/翻转、全屏、幻灯片、胶片条、EXIF、大图分块与 LRU 纹理缓存。
- 图片与媒体格式：JPG、PNG、APNG、GIF、BMP、WebP、TIFF、ICO、SVG，以及 FFmpeg 视频与 cpal 音频输出。
- 压缩包：ZIP / 7z / tar 家族、嵌套压缩包、包内图片与 GIF、ZIP 文件名 UTF-8/GBK/CP437 解码。
- 统一远程连接层：SMB、WebDAV、SFTP 共用目录树、缩略图、预览、查看器、GIF/视频缓存与凭据管理。
- 多语言（简体中文 / English / 自定义语言包）、界面字体与字号、主题、便携模式、设置持久化与数据迁移。
- 跨平台发布工作流：Windows x64 签名 EXE + 便携 ZIP、macOS arm64/x64 `.app` ZIP、Linux x64/arm64 ZIP 共 6 种包，并生成 `SHA256SUMS.txt`。
- 版本号显示构建提交短哈希（如 `1.0.0_7efaeed`），About 与 Windows 产品版本同步；CI / Release 通过 `PIKOVIEWER_BUILD_COMMIT` 注入提交信息。
- 收藏夹：工具栏 `…` 菜单收藏/取消当前本地文件夹，侧栏“收藏”分组与右键取消。
- 查看器信息面板直方图（RGB / 亮度，静态图；大图基于概览统计）。
- 全屏文件信息叠加（默认开启，信息面板打开时隐藏，可在设置关闭）。
- 滚轮行为设置：缩放（默认）/ 翻页（`Ctrl+滚轮` 缩放）。
- 查看器快捷键：`Home/End`、`PgUp/PgDn`、`Alt+←/→` 同级文件夹、`A`/`B`/`L`、`E` 外部编辑器。
- 幻灯片随机顺序与约 220ms 淡入过渡。
- 外部编辑器设置（名称 + 命令 + 参数模板，占位符 `{path}`/`{name}`/`{dir}`），右键菜单与 `E` 快捷键。
- 新建文件夹（`Ctrl+Shift+N`）与应用内复制/剪切/粘贴（`Ctrl+C/X/V`，仅本地，冲突可选择跳过/覆盖/取消）。
- 批量重命名：模板 `{name}`/`{n}`/`{n:N}`、实时预览、跨平台非法/保留文件名与批内冲突校验、仅大小写改名、两阶段交换/循环及失败回滚；入口为右键/`…` 菜单/多选 `F2`。
- 多图对比：2–4 张静态图片 900px 预览网格，`P`/右键/`…` 菜单入口，共享缩放/平移、失败占位与 `Esc` 返回。
- 查看器放大镜：静态图片适应窗口时按住左键显示约 2.5× 源像素 loupe（分块大图使用概览纹理）；`Ctrl/Cmd+拖拽` 选区放大，过小选区忽略。
- 统一导出管线：JPG/JPEG/PNG/BMP/TIFF 导出（JPEG 质量 1–100、透明白底）、旋转/翻转、裁剪、等比/非等比缩放与重采样滤镜；输出只保留像素不携带 EXIF/GPS/XMP/ICC/注释，永不覆盖源文件，覆盖其他目标需二次确认，临时文件写入与备份替换保障失败安全。
- 查看器 `导出` 菜单 / `S` 另存为、调整尺寸；浏览器右键另存为/调整尺寸；后台导出 worker，运行中锁定对话框。
- 查看器裁剪模式（`X`）：自由/1:1/4:3/3:2/16:9 比例、画布拖选与遮罩/尺寸提示、`裁剪并保存…` 联动导出对话框、`Esc` 取消。
- 联系表导出：右键/`…` 菜单，白底 JPEG/PNG 单图，可配置列数、缩略图宽度、间距、是否显示文件名（内嵌字体绘制），输出基础目录回退、尺寸上限、源文件冲突与覆盖确认。

### 安全与稳定性

- SFTP 使用当前用户 `~/.ssh/known_hosts` 校验服务器主机密钥：首次连接按 TOFU 自动记录，已有记录不匹配（包括算法不同）或格式无法校验时拒绝连接，known_hosts 读写失败时 fail closed；支持通配主机模式。
- 远程连接密码继续仅存储在系统凭据库（Windows Credential Manager / macOS Keychain / Linux Secret Service），`settings.json` 不保存明文密码；损坏的 `settings.json` 会备份为 `.json.corrupt` 后回退默认值。
- WebDAV 支持 HTTP/HTTPS、Basic 认证与显式自签名证书放行；SMB/SFTP 采用纯 Rust 客户端；远程文件与 PROPFIND 响应均施加读取上限。
- 视频播放帧缓冲有界，暂停/慢消费者不会持续累积内存；单张图片像素上限收紧至 100MP，嵌套压缩包读取按 128MB 上限提前截断。
- 全面审查后加固：批量重命名执行前重新校验目标并预留临时文件；导出/联系表实时校验与运行锁定；联系表按文件名顺序列表与基础目录；APNG 首帧导出；裁剪拖拽起点、比例预览与缩放默认尺寸；裁剪模式禁止旋转/翻转/切图；对比视图 pan clamp 与 worker panic 兜底；EXIF/GPS 元数据剥离与覆盖写入测试；安全写入拒绝递归删除目录并报告备份清理失败。

### 验证

- 单元测试覆盖虚拟路径（含 Windows UNC）、归档、缩略图缓存、配置持久化、WebDAV mock 往返、SFTP known_hosts 行为，以及设置、收藏夹、直方图、同级文件夹、滚轮阈值、外部编辑器参数模板、文件操作、批量重命名、多图对比、查看器几何、导出管线、裁剪、联系表等。
- 并入前（2026-12-22）历史记录：Windows 本机 257 项测试全部通过，`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、release 构建与 GUI 冒烟脚本通过（冒烟覆盖新增批量重命名、对比、裁剪、导出对话框与联系表界面）；257 为当时测试数，后续新增测试使当前为 258。
- 2026-12-30 发布前复核：`cargo fmt --check`、`cargo check --locked --workspace`、`cargo clippy --locked --workspace --all-targets -- -D warnings`、`cargo test --locked --workspace`（Windows 258 passed）通过。

### 已知限制

- 远程连接为只读浏览体验：不支持直接浏览远程压缩包、远程递归搜索/mtime 监听与远程视频流式播放（远程视频需先缓存到本地）。
- Windows 发布包使用自签名发布者证书，其他电脑可能显示未知发布者/SmartScreen 警告；macOS `.app` 为 ad-hoc 签名，可能触发 Gatekeeper 提示。
- 视频/音频播放需要系统安装 FFmpeg；未安装时不影响图片、GIF、压缩包和远程图片浏览。
- 音频输出在无可用设备时静默降级。
- 暂不支持 HEIC/AVIF/RAW、压缩包内视频、文件拖出/文件关联/安装包与完整无障碍/UI 自动化。
