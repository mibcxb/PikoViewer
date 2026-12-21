# 代码质量与验证基线

本文件记录 PikoViewer 当前的质量门禁与验证方式，供本地开发和 CI 对齐。

## 每次提交前

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

要求：全部通过；单元测试中包含 `i18n::tests::every_literal_ui_key_has_english_translation`，扫描 `src/` 中的 `crate::i18n::t/tf` 字面量 key，要求 `locales/en.json` 全部覆盖（测试模块除外）。

## 覆盖基线

Linux CI（`.github/workflows/ci.yml`）在执行测试后运行：

```bash
cargo llvm-cov --all-targets --lcov --output-path lcov.info
cargo llvm-cov report --summary-only
```

`lcov.info` 作为 `coverage-lcov` artifact 上传，summary 输出到 CI 日志。当前基线为“能稳定产出覆盖率报告并保留产物”；待积累多轮 CI 数据后再设置行覆盖率阈值，避免引入任意门槛。

## GUI 冒烟脚本

在有桌面会话的机器上，先构建 release，再运行：

```bash
python scripts/smoke_screenshots.py --exe target/release/PikoViewer.exe
# macOS/Linux 使用默认路径 target/release/PikoViewer
```

脚本会生成临时 PNG 图片、`.tar.gz` 归档和空目录并运行六个冒烟场景：

- 浏览页截图；
- 单图查看器截图；
- tar.gz 归档浏览截图；
- 900×650 窄窗口归档浏览截图（响应式工具栏与面包屑）；
- 空目录空状态截图；
- 设置页网络连接区域截图。

每个场景断言进程退出成功、PNG 文件存在、PNG 签名合法、尺寸至少 640×480、文件大小非空。可通过 `--out-dir DIR` 保留截图。

发布前检查清单见 [RELEASE_CHECKLIST.md](RELEASE_CHECKLIST.md)。

## 依赖卫生

- `cargo tree --duplicates`：检查重复传递依赖版本；当前已关闭 `zip` 不需要的默认特性（仅保留 deflate）并将 `windows-sys` 直接依赖对齐到 0.61，重复 crate 名称从 19 个降到 11 个，剩余主要来自 `eframe`/`sevenz-rust`/`smb2` 的传递版本链。
- `python scripts/generate_third_party_notices.py`：依赖变化后刷新 `THIRD_PARTY_NOTICES.md` 与 `THIRD_PARTY_LICENSES.txt`；
- `cargo tree --target x86_64-unknown-linux-gnu -e normal --depth 1` 等目标解析检查跨平台依赖是否完整。

## 已知未覆盖项

- macOS/Linux 实机运行与 Linux 桌面剪贴板/壁纸差异；
- 真实 SMB/NAS 端到端连接；
- 完整 UI 自动化/无障碍回归（目前只有冒烟截图和核心单测）。
