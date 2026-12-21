# PikoViewer 发布检查清单

用于 PikoViewer 正式版本发布前的一致验证。所有发布动作（tag、GitHub Release、下载区上传、页面发布、Secrets 修改）都必须先获得用户明确确认。

## 1. 预检

- [ ] 当前分支为 `master`，工作区没有待提交的源码/文档修改；不提交 `.dsh/`、`AGENTS.md`、`target/`、临时脚本或证书。
- [ ] `Cargo.toml` `[package] version` 与计划发布版本一致（1.0.0）。
- [ ] 阅读 `docs/CROSS_PLATFORM.md`、`docs/QUALITY.md`、`.github/workflows/ci.yml`、`.github/workflows/release.yml`。

## 2. 本地质量门

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
python scripts\smoke_screenshots.py --exe target\release\PikoViewer.exe
```

- [ ] fmt 通过
- [ ] clippy 通过（警告即错误）
- [ ] 测试通过，记录数量：Windows `____ passed`；macOS/Linux `____ passed`
- [ ] release 构建成功
- [ ] GUI 冒烟六场景通过（无桌面会话时记录原因，不能声称通过）

## 3. 功能验收

- [ ] 本地浏览：目录树、排序、搜索、多选、右键菜单、删除/重命名确认。
- [ ] 查看器：缩放/平移/旋转/翻转/全屏/幻灯片/胶片条、EXIF、大图分块加载。
- [ ] 压缩包：ZIP / 7z / tar 家族列目录与读取、嵌套包、包内 GIF、损坏/加密包错误提示。
- [ ] 远程连接：设置页添加/连接/断开/删除 SMB、WebDAV、SFTP，目录树根节点与凭据行为。
- [ ] WebDAV mock/服务端往返：PROPFIND 列表、中文文件名读取、元数据。
- [ ] SFTP mock/服务端往返：密码/私钥认证、目录列举、Unicode 文件名读取。
- [ ] SFTP known_hosts：首次连接自动学习、二次连接匹配、替换服务器密钥后拒绝连接。
- [ ] 设置/多语言/便携模式：语言切换、字体、字号、`portable.flag` 数据目录。
- [ ] 真实 SMB/WebDAV/SFTP 服务验收状态如实记录（无环境时标注“未完成真实服务验收”及原因）。

## 4. 6 种发布包验证

发布工作流：`.github/workflows/release.yml`，构建的 6 种包：

- `PikoViewer.exe`
- `PikoViewer-1.0.0-windows-x64-portable.zip`
- `PikoViewer-1.0.0-macos-arm64.zip`
- `PikoViewer-1.0.0-macos-x64.zip`
- `PikoViewer-1.0.0-linux-x64.zip`
- `PikoViewer-1.0.0-linux-arm64.zip`
- 汇总产物：`SHA256SUMS.txt`

验证步骤：

- [ ] 经用户确认后，手动触发 `release.yml`（`publish_release=false`），确认 `windows`、`macos (arm64)`、`macos (x64)`、`linux (x64)`、`linux (arm64)`、`release` 全部成功。
- [ ] 下载 `release-bundle`，确认包含上述 6 个包 + `SHA256SUMS.txt`，哈希与文件一致。
- [ ] 记录工作流 run id：`____________`

## 5. 发布动作确认门

执行以下任一动作前必须获得用户明确确认：

- [ ] 手动触发 `release.yml`（即使 `publish_release=false`）
- [ ] 创建/推送 `v1.0.0` tag
- [ ] 创建或修改 GitHub Release
- [ ] 修改仓库 Secrets/Variables
- [ ] 运行不带 `-DryRun` 的 `scripts/deploy-download.ps1`

## 6. 下载区上传

1. 从已发布的 `v1.0.0` GitHub Release 下载 **完全一致的 6 个资产** 与 `SHA256SUMS.txt` 到临时目录。
2. 逐项校验 SHA-256 与 `SHA256SUMS.txt` 一致，不使用本地 `target/release` 的旧产物。
3. 先预演（路径按实际临时目录替换）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\deploy-download.ps1 -DryRun `
  -ExePath <temp>\PikoViewer.exe `
  -PortableZipPath <temp>\PikoViewer-1.0.0-windows-x64-portable.zip `
  -MacArm64ZipPath <temp>\PikoViewer-1.0.0-macos-arm64.zip `
  -MacX64ZipPath <temp>\PikoViewer-1.0.0-macos-x64.zip `
  -LinuxX64ZipPath <temp>\PikoViewer-1.0.0-linux-x64.zip `
  -LinuxArm64ZipPath <temp>\PikoViewer-1.0.0-linux-arm64.zip
```

- [ ] 预演输出文件列表/大小/SHA-256 与 Release 资产一致
- [ ] 获得用户确认后去掉 `-DryRun` 正式上传
- [ ] 检查 `apps.mibcxb.org` `git diff` 仅包含预期的 `PikoViewer/release.json` 与 `PikoViewer/index.html` 变化
- [ ] 页面发布按需另行确认

## 7. 线上验证

- [ ] 访问 `https://apps.mibcxb.org/PikoViewer/` 显示版本 1.0.0
- [ ] 6 个下载链接均返回有效文件，大小与 SHA-256 与 Release 一致
- [ ] GitHub Release 资产与 `SHA256SUMS.txt` 可见

## 8. 1.0.0 实际记录

| 项目 | 结果 |
|---|---|
| 日期 | 2026-12-21 |
| 本地 fmt/clippy | 待记录 |
| 本地测试 | 待记录 |
| release 构建 | 待记录 |
| Windows GUI 冒烟 | 待记录 |
| WebDAV mock | 待记录 |
| SFTP mock + known_hosts | 待记录 |
| 真实 SMB/WebDAV/SFTP 服务 | 未完成真实服务验收（记录原因/环境） |
| release.yml 验证 run | 待记录 |
| GitHub Release `v1.0.0` | 待用户确认后记录 |
| 下载区/线上验证 | 待用户确认后记录 |

发布后可以追加文档提交记录实际结果，不移动已创建的 `v1.0.0` tag。
