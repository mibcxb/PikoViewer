# Revamp 进度账本

分支：`revamp/plan`（基线 `master` = `f1c2950`，M0 已合并）
设计：`docs/rImageViewer-revamp-plan.md`

- [x] M0 工程基线
- [x] M1 稳定性与性能
- [x] M2 查看体验
- [x] M3 文件操作与系统集成
- [x] M4 UI 重做
- [x] 最终回归（fmt/clippy/25 测试/release 冒烟截图；独立审查待做）

## 关键决定
- 继续使用 egui 0.38 + glow。
- 阶段 1 先修正确性/性能，再动查看层。
