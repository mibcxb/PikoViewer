# Revamp 进度账本

分支：`master`（`revamp/plan` 已合并并删除）
设计：`docs/pikoviewer-revamp-plan.md`

- [x] M0 工程基线
- [x] M1 稳定性与性能
- [x] M2 查看体验
- [x] M3 文件操作与系统集成
- [x] M4 UI 重做
- [x] 最终回归（fmt/clippy/25 测试/release 冒烟截图；独立审查待做）
- [x] P0 T-01..T-14：缩略图失效/配额/孤儿清理、嵌套压缩包、包内操作、扫描线程池、目录树异步、解压前尺寸校验、GIF/视频画布交互与纹理复用、自然/降序/类型排序、隐藏文件提示、搜索防抖取消、长路径与归档细节、窗口位置持久化、错误态与重试、DPI 缩略图分档
- [x] P1 T-16..T-21（主题、TIFF/WebP/APNG 提示、音视频、分块大图、UI 模块拆分）
- [ ] T-22 文件拖出 / 文件关联 / 安装包（待做）
- [x] 后续增强（0.9.x）：SMB/Samba 多路径与系统凭据库、运行时多语言与便携模式、归档虚拟路径无歧义编码、压缩包内 GIF、tar/tar.gz/tar.bz2/tar.xz、自动化质量门与冒烟脚本

## 关键决定
- 继续使用 egui 0.38 + glow。
- 阶段 1 先修正确性/性能，再动查看层。

## P0 修复补充（T-01..T-15）
- 缩略图缓存表去掉 `UNIQUE(path)` 并重建旧表，缓存 key 包含 DPI 像素档（224/336/448）；删除/重命名同步清理内存与 DB。
- 嵌套压缩包路径内部使用 NUL 分隔符（展示为 `!/`）切分，面包屑与上级目录递归生成；zip 文件名统一斜杠，加密 zip 明确提示，7z 缓存最近一个条目（固实块不同条目仍需从块首解压）。
- 长路径 I/O 在 Windows 下自动转为 `\\?\` 形式（`paths::io_path`）。
- 搜索 250ms 防抖 + 代数取消，搜索与扫描都不会被慢盘阻塞后续请求。

## 跨平台审计（2026-12-15）
- 修复严重依赖分组错误：crossbeam/rusqlite/sha2/image/zip/sevenz-rust 原被误放在 Windows 专属依赖下，已移回通用依赖。
- 图标编译期嵌入；配置/缓存目录支持 Windows APPDATA、macOS Application Support/Caches、Linux XDG。
- ZIP 旧式 GBK 文件名改用纯 Rust encoding_rs，全平台可用。
- 字体候选扩展 + Linux c-match 动态查找；FFmpeg 增加 macOS/Linux 常见路径；macOS/Linux 实现访达定位、壁纸尝试、挂载点/磁盘根目录、XDG 用户目录。
- 测试改为路径分隔符无关并新增 Unix 路径组件测试；新增 docs/CROSS_PLATFORM.md 与三平台 CI 工作流。
- 待真实机器/CI 验证：macOS/Linux 构建运行（当前 Windows 主机交叉检查停在 alsa-sys pkg-config，属交叉环境限制），以及非 Windows 的窗口位置 clamp。
