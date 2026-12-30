# PikoViewer 发布检查清单

用于 PikoViewer 正式版本发布前的一致验证。所有发布动作（tag、GitHub Release、下载区上传、页面发布、Secrets 修改）都必须先获得用户明确确认。

**当前状态（2026-12-30）：** `Cargo.toml` 版本号为 `1.0.0`；`v1.0.0` git tag 与 GitHub Release 尚未发布（待所有者授权；远程仅 `master` 分支、无任何 tag，GitHub Releases 为空）。下载页 `https://apps.mibcxb.org/PikoViewer/` 当前展示 2026-12-23 上传的 1.0.0 命名产物（6 个下载文件均可访问），这些文件由 `scripts/deploy-download.ps1` 独立上传，并非来自已发布的 GitHub Release；下列待办项仍待完成。

## 1. 预检

- [ ] 当前分支为 `master`，工作区没有待提交的源码/文档修改；不提交 `.dsh/`、`AGENTS.md`、`target/`、临时脚本或证书。
- [ ] `Cargo.toml` `[package] version` 与计划发布版本一致（1.0.0）。
- [ ] 仓库 Variable `WINDOWS_CERT_THUMBPRINT` 已存在且为预期签名证书的 40 位 SHA-1 十六进制指纹（当前自签证书：`3731ECF94DFD8EEC367B484BC4F75E38855830B9`）；缺失、格式非法或与导入证书不一致时 `release.yml` 的 Windows job 会直接失败（fail-closed）。
- [ ] 阅读 `docs/CROSS_PLATFORM.md`、`docs/QUALITY.md`、`.github/workflows/ci.yml`、`.github/workflows/release.yml`。

## 2. 本地质量门

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
python scripts\smoke_screenshots.py --exe target\release\PikoViewer.exe
```

- [x] fmt 通过
- [x] clippy 通过（警告即错误）
- [x] 测试通过：Windows `258 passed`（`cargo test --locked --workspace`，2026-12-30 复核）；macOS 预期 `256 passed`、Linux 预期 `255 passed`（按当前源码 `#[cfg]` 统计：5 个 Windows-only、1 个 Windows/macOS-only、2 个 Unix-only、1 个 not(Windows) 测试；以 CI 实际输出为准）
- [x] release 构建成功
- [x] GUI 冒烟六场景通过（browse / single / tar_archive / narrow_archive / empty_folder / settings_smb）

## 3. 功能验收

- [ ] 本地浏览：目录树、排序、搜索、多选、右键菜单、删除/重命名确认。
- [ ] 查看器：缩放/平移/旋转/翻转/全屏/幻灯片/胶片条、EXIF、大图分块加载。
- [ ] 压缩包：ZIP / 7z / tar 家族列目录与读取、嵌套包、包内 GIF、损坏/加密包错误提示。
- [ ] 远程连接：设置页添加/连接/断开/删除 SMB、WebDAV、SFTP，目录树根节点与凭据行为。
- [x] WebDAV mock/服务端往返：PROPFIND 列表、中文文件名读取、元数据（`cargo test` 内 mock 测试通过）。
- [x] SFTP mock/服务端往返：密码认证、目录列举、Unicode 文件名读取（临时 Paramiko mock 通过）。
- [x] SFTP known_hosts：首次连接自动学习、二次连接匹配、替换服务器密钥后拒绝连接且 known_hosts 未被改写（临时 Paramiko mock 通过）。
- [ ] 设置/多语言/便携模式人工交互验收（编译器/i18n/冒烟覆盖部分；完整人工交互待桌面验收）。
- [x] 真实 SMB/WebDAV/SFTP 服务验收状态如实记录：当前环境完成了 WebDAV/SFTP mock 与 SFTP known_hosts 回归；未连接真实 SMB NAS/真实 WebDAV/SFTP 服务器，真实服务验收待用户环境确认。

## 4. 6 种发布包验证

发布工作流：`.github/workflows/release.yml`，构建的 6 种包：

- `PikoViewer.exe`
- `PikoViewer-1.0.0-windows-x64-portable.zip`
- `PikoViewer-1.0.0-macos-arm64.zip`
- `PikoViewer-1.0.0-macos-x64.zip`
- `PikoViewer-1.0.0-linux-x64.zip`
- `PikoViewer-1.0.0-linux-arm64.zip`
- 汇总产物：`SHA256SUMS.txt`
- 说明：这里的 Windows 产物是已签名 EXE（绿色便携程序本身）+ 便携 ZIP，仓库当前不生成 Windows 安装器。

验证步骤：

- [ ] 经用户确认后，从 `master` 手动触发 `release.yml`（`publish_release=false`），确认 `guard`、`windows`、`macos (arm64)`、`macos (x64)`、`linux (x64)`、`linux (arm64)`、`release` 全部成功。
- [ ] 下载 `release-bundle`，确认包含上述 6 个包 + `SHA256SUMS.txt`，哈希与文件一致。
- [ ] 记录签名者 Subject、证书指纹（应与 `WINDOWS_CERT_THUMBPRINT` 完全一致）、时间戳与验签结果（含 `scripts/verify-windows-signatures.ps1 -Thumbprint <WINDOWS_CERT_THUMBPRINT> -AllowSelfSigned` 输出）：
  - Subject：`____________`；指纹：`____________`；时间戳（含 RFC3161 计数签名）：`____________`；验签结果：`____________`
- [ ] 发布 GitHub Release 时确认：Release 以触发提交创建（`--target "$GITHUB_SHA"`）；若 Release 已存在默认失败，不会无条件覆盖；仅在确需修复重跑且所有者确认后，手动触发并将 `allow_overwrite_release` 设为 `true` 才允许 `gh release upload --clobber` 替换资产（仅替换现有 Release 资产，不修改 tag target 与 release notes）。发布脚本在调用 `gh` 前校验 `dist/` 恰好包含 5 个平台 zip（`windows-x64-portable`、`macos-arm64`、`macos-x64`、`linux-x64`、`linux-arm64`）及 `SHA256SUMS.txt` 与 4 个声明文件齐全，缺失/多余即失败；`gh release view` 仅将明确的 404 / release not found 视为不存在，其余错误（超时/5xx/权限/限流）诊断后失败。
- [ ] 记录工作流 run id：`____________`

## 5. 发布动作确认门

执行以下任一动作前必须获得用户明确确认：

- [ ] 手动触发 `release.yml`（即使 `publish_release=false`）
- [ ] 创建/推送 `v1.0.0` tag
- [ ] 创建或修改 GitHub Release（含 `allow_overwrite_release=true` 覆盖已有 Release 资产）
- [ ] 修改仓库 Secrets/Variables（含 `WINDOWS_CERT_THUMBPRINT`）
- [ ] 运行不带 `-DryRun` 的 `scripts/deploy-download.ps1`

## 6. 下载区上传

1. 待 `v1.0.0` GitHub Release 发布后，从该 Release 下载 **完全一致的 6 个包文件** 与 `SHA256SUMS.txt` 到临时目录（Release 同时附带 `LICENSE`、`NOTICE`、`THIRD_PARTY_NOTICES.md`、`THIRD_PARTY_LICENSES.txt` 四个声明文件，不属于这 6 个包）。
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
| 本地 fmt/clippy | 通过（`cargo fmt --check`、`cargo clippy --locked --all-targets -- -D warnings`） |
| 本地测试 | Windows `258 passed`（`cargo test --locked --workspace`，2026-12-30 复核；并入前旧记录为 144 passed） |
| release 构建 | 通过（修复后重新执行 `cargo build --release`，约 6m03s） |
| Windows GUI 冒烟 | 修复后重跑 6/6 通过（1280×820 或 900×650，PNG 校验正常） |
| WebDAV mock | 通过（`webdav_client_roundtrip_against_mock_server`） |
| SFTP mock + known_hosts | 通过（Paramiko mock：首次学习、二次匹配、换密钥拒绝且 known_hosts 行数不变） |
| 真实 SMB/WebDAV/SFTP 服务 | 未完成真实服务验收（当前环境无真实 NAS/服务器端点） |
| 2026-12-30 发布前复核 | 本地 fmt/check/clippy/test 通过（`--locked`，`258 passed`）；CI 结果以 push 后 `ci.yml` 为准 |
| release.yml 验证 run | 待用户确认后记录（`v1.0.0` tag 与 GitHub Release 尚未发布） |
| GitHub Release `v1.0.0` | 待用户确认后记录（尚未发布） |
| 签名者 Subject / 证书指纹（=`WINDOWS_CERT_THUMBPRINT`）/ 时间戳 / 验签结果 | 待用户确认后记录（当前 Windows 为自签过渡态，`-AllowSelfSigned` 校验，证书不受系统信任） |
| 下载区/线上验证 | 待用户确认后记录（下载页已有 2026-12-23 上传的 1.0.0 命名文件，非 GitHub Release 产物） |

发布后可以追加文档提交记录实际结果，不移动已创建的 `v1.0.0` tag。
