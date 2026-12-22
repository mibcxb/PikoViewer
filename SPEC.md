# 微图 PikoViewer 软件规格说明书

> 版本:1.0.0  
> 文档状态:1.0.0 正式版  
> 最后更新:2026-12-21

---

## 1. 概述

PikoViewer（微图）是一个基于 **Rust + egui/eframe** 开发的极简跨平台图片浏览器,采用**类 FastStone** 布局(左侧快速访问与目录树 + 中间缩略图网格 + 右侧预览与信息栏)。除图片浏览外,还支持 **GIF 动画、视频播放、zip/7z/tar 家族压缩包浏览、SMB/Samba、WebDAV 与 SFTP 远程共享浏览** 等扩展能力。

- **技术栈**:Rust(edition 2024)、egui/eframe 0.38(glow 渲染)、image 0.25(图像编解码)、rusqlite(SQLite 缩略图缓存)、zip / sevenz-rust / tar / 纯 Rust flate2 / bzip2 / lzma-rust2(压缩包)、resvg(SVG/图标栅格化)、kamadak-exif(EXIF)、encoding_rs(旧式 ZIP 文件名)、cpal(音频输出)、smb2(纯 Rust SMB2/3 客户端)、tokio(SMB 运行时)、FFmpeg CLI(视频/音频解码)。
- **跨平台**:Windows / macOS / Linux 均可编译运行;无 JVM 等运行时依赖,单可执行文件分发。

### 1.1 当前工程状态（M0–M4 + P0/P1 + 1.0，2026-12-21）

- 模块：`paths` / `model` / `fs_scan` / `archive` / `decode` / `thumbnail` / `media` / `tile` / `remote` / `smb` / `webdav` / `sftp` / `secrets` / `file_ops` / `ui` / `config` / `platform` / `i18n`；UI 按 `ui/viewer.rs`、`ui/browse.rs`、`ui/tree.rs`、`ui/settings.rs` 拆分，`main.rs` 负责生命周期与 worker 调度。
- 测试：Windows 171（本机实测）/ macOS 167 / Linux 166（按平台条件编译统计）个单元测试覆盖虚拟路径（含 `!/` 名称与嵌套归档）、远程路径与连接配置/密码序列化、SFTP known_hosts/TOFU 与 WebDAV mock 往返、嵌套 zip、压缩包内 GIF、ZIP 文件名编码（UTF-8/GBK/CP437）、tar / tar.gz / tar.bz2 / tar.xz 读取与嵌套归档、归档读写大小上限、缩略图 DPI 分档与 SQLite 淘汰、隐藏文件与排序、面包屑（含窄窗口省略策略）、EXIF/SVG/TIFF 元数据、tile 几何、ffprobe JSON、PCM 解码、设置往返与原子保存（含远程连接、语言、收藏夹、滚轮模式与外部编辑器字段）、语言包解析/回退/加载及字面量 key 同步检查、系统语言解析与便携数据目录、直方图、同级文件夹、外部编辑器参数模板、新建文件夹与粘贴计划/执行。
- 后台：异步目录扫描（有界线程池）、多 worker ArchiveService（各自句柄缓存，读取有大小上限）、4 缩略图 worker + 预览 worker + 视频/音频 worker + 大图 tile worker、远程连接/元数据后台线程；worker panic 仍返回失败结果，缩略图/预览有负缓存。
- 查看器：EXIF 方向、光标锚点缩放、拖拽平移、双击 Fit/1:1、旋转/翻转（含 GIF/视频画布与分块大图）、全屏、深色画布、顶部固定胶片条、底部固定工具栏、幻灯片、信息/EXIF 面板；大图按需分块加载。
- 界面与多语言：内置简体中文 / English，启动跟随系统语言，设置页可即时切换；支持 `<数据目录>/lang/*.json` 自定义语言包（schema 与 winapp-updater 一致，缺失条目回退 base/en/中文源串）；便携模式（可执行文件旁放置 `portable.flag`）将配置/缓存/语言包保存到 `data/` 下，无需安装。
- 浏览与文件操作：界面语言可切换、单行工具栏、浅色/深色/跟随系统主题、快速访问 + 收藏夹文件夹 + 异步目录树 + 树下 4:3 预览、去卡片化网格、多选、右键菜单、删除到回收站、重命名、异步复制图片/路径、定位、设为桌面背景尝试、拖入文件/文件夹、新建文件夹、应用内复制/剪切/粘贴（本地路径、冲突跳过/覆盖/取消）、递归搜索防抖与取消、目录 mtime 监听、设置持久化（Windows `%APPDATA%/PikoViewer`、macOS `Application Support`、Linux XDG，便携模式为 exe 旁 `data/`，2 秒去抖保存）。
- 第一档增强：查看器信息面板 RGB/亮度直方图（静态图，大图基于概览统计）、全屏文件信息叠加（默认开启，信息面板打开时隐藏）、滚轮行为（缩放/翻页）、快捷键补齐（Home/End、PgUp/PgDn、Alt+←/→ 同级文件夹、A/B/L、E 外部编辑器）、幻灯片随机顺序与 220ms 淡入、外部编辑器（名称+命令+参数模板，占位符 `{path}`/`{name}`/`{dir}`，不经过 shell）。
- 视频/音频：FFmpeg 视频帧 + cpal PCM 音频输出、暂停/Seek/静音/音量、音频时钟驱动视频节奏；大图 tiling（概览 + 1024px 瓦片 LRU）。
- 远程连接（`remote` 统一抽象 + `smb` / `webdav` / `sftp`）：设置页“网络连接（SMB / WebDAV / SFTP）”区域，协议选择后可添加多个路径（SMB：主机/共享/子目录；WebDAV：HTTP(S) URL/子目录/可选认证/自签名证书放行；SFTP：主机/端口/目录/用户名/密码或私钥文件），后台连接不阻塞 UI，已连接/已保存路径管理（连接、断开、删除；密码经 `secrets`/`keyring` 存入系统凭据库，settings.json 仅保存 `password_saved` 标记，旧明文密码启动时自动迁移，删除路径同步删除密码）；所有协议共用目录树、扫描、缩略图、预览、查看器、GIF/视频缓存与远程读取管线；远程暂不支持直接浏览压缩包、递归搜索与自动监听，远程视频先下载到缓存再播放；SFTP 使用 `~/.ssh/known_hosts` 校验主机密钥（首次连接按 TOFU 自动记录，已有记录不匹配时拒绝连接）。每条路径作为独立目录树根节点与“此电脑”并列显示，未连接根节点点击触发自动连接并导航，目录懒加载；远程图片支持缩略图、预览、全图/分块查看、GIF、信息/EXIF、复制图片/路径；远程视频按需下载到缓存目录后播放；元数据与文件字节有内存缓存和并发下载去重。
- 格式：JPG/PNG/APNG(首帧)/GIF/BMP/WebP(含动图提示)/TIFF(多页提示)/ICO/SVG/zip/7z/tar/tar.gz/tar.bz2/tar.xz/嵌套压缩包/FFmpeg 视频；压缩包内 GIF 可播放，包内视频暂不支持。
- 跨平台：代码与依赖（含纯 Rust smb2 与纯 Rust tar 家族解码）已按 Windows/macOS/Linux 整理；Windows、macOS（Apple Silicon）与 Ubuntu 24.04 x86_64 均已实机验证（fmt/clippy/测试/release 构建/截图冒烟；Linux 在 Xvfb + 软件 OpenGL 下完成），真实桌面剪贴板/壁纸/输入法与真实远程服务仍待手动验证（见 `docs/CROSS_PLATFORM.md`）。
- 已知限制：Windows 长路径已统一清理；归档虚拟路径仍以 `PathBuf` 为载体，但内部使用 NUL 分隔符（展示为 `archive!/inner`），不会与真实文件名或包内条目中的 `!/` 混淆；压缩 tar 不支持随机访问，列目录/读取需从头流式扫描；SMB/WebDAV/SFTP 暂不支持直接浏览远程压缩包，远程目录暂不支持递归搜索与 mtime 自动监听，远程视频需完整下载到缓存后播放；内置界面翻译仅简体中文/English，其他语言需自定义语言包，RTL 排版支持不完整；HEIC/AVIF/RAW、包内视频、音频不可用设备提示、T22 拖出/文件关联/安装包仍待做。

---

## 2. 功能需求

### 2.1 核心浏览功能

| 编号 | 功能 | 说明 |
|---|---|---|
| F-01 | 目录树浏览 | 左侧盘符 + 递归目录树,单击导航、折叠/展开,当前目录蓝色高亮 |
| F-02 | 文件系统网格 | 右侧缩略图网格展示当前目录的子文件夹、图片、视频、压缩包 |
| F-03 | 网格尺寸调节 | 小 / 中 / 大 三档瓦片（112 / 144 / 176）+ 工具栏“尺寸”菜单 |
| F-04 | 排序 | 按文件名 / 文件大小 / 创建时间 / 修改时间排序 |
| F-05 | 搜索过滤 | 按文件名子串过滤(大小写不敏感) |
| F-06 | 面包屑路径栏 | 可点击路径分段导航 + 复制路径 |
| F-07 | 底部统计 | 显示当前目录条目数 |
| F-08 | 系统文件过滤 | 过滤隐藏/系统文件与系统目录(见 5.4) |
| F-09 | 缩略图 | 保持宽高比居中显示,文件类型角标,视频播放图标覆盖 |

### 2.2 图片查看

| 编号 | 功能 | 说明 |
|---|---|---|
| F-10 | 单图查看 | 双击缩略图打开;图片居中显示 |
| F-11 | 缩放 | 按钮 -/+、键盘 `-`/`+`/`=`、滚轮缩放 |
| F-12 | 适应窗口 / 100% | Fit 适应窗口;100% 按原始像素显示 |
| F-13 | 翻页 | 上/下一张按钮、键盘 `←`/`→` |
| F-14 | 返回 | Back 按钮、`Esc`、单击图片 |
| F-15 | 状态栏 | 显示图片尺寸与缩放百分比 |

### 2.3 预览面板

| 编号 | 功能 | 说明 |
|---|---|---|
| F-16 | 图片预览 | 单击网格项,左下角预览面板显示,随窗口缩放自适应 |
| F-17 | 视频预览 | 迷你播放器:Play/Pause + 可拖动进度条 + 时间,点击画面进入详情 |
| F-18 | 元信息 | 文件名 / 分辨率 / 大小(右对齐显示) |
| F-19 | 目录/压缩包占位 | 显示文件夹/归档图标占位 |

### 2.4 动图与视频

| 编号 | 功能 | 说明 |
|---|---|---|
| F-20 | GIF 动画 | 双击播放,GIF 帧率循环;自动降采样超大帧,上限 300 帧 / 128MB;单纹理复用 |
| F-21 | 视频播放 | 双击播放;Play/Pause、可拖动进度条(seek)、时间显示 |
| F-22 | 视频缩略图 | ffmpeg 抽取首帧生成,进入 SQLite 缓存 |
| F-23 | 视频保护 | 解码分辨率限制 ≤1280px;支持 mp4/mkv/avi/mov/webm/flv/wmv/m4v/ts/mpg/mpeg/3gp/ogv |

### 2.5 压缩包

| 编号 | 功能 | 说明 |
|---|---|---|
| F-24 | 压缩包浏览 | 网格显示 .zip/.7z/.tar/.tar.gz/.tgz/.tar.bz2/.tbz2/.tar.xz/.txz;双击进入包内虚拟目录浏览 |
| F-25 | 包内导航 | 支持子目录、嵌套压缩包;面包屑/Up 可逐级退出 |
| F-26 | 包内图片 | 缩略图、预览、查看均从压缩包内存解压解码;包内 GIF 可播放 |
| F-27 | 压缩包格式 | zip / 7z / tar / tar.gz / tar.bz2 / tar.xz(纯 Rust 库),兼容 zip 内 `/` 与 `\` 路径分隔符 |

### 2.6 图库整理与查看器增强（第一档，2026-12-22）

| 编号 | 功能 | 说明 |
|---|---|---|
| F-28 | 收藏夹文件夹 | 工具栏 `…` 菜单收藏/取消当前本地文件夹；侧栏“收藏”分组单击跳转、右键取消收藏；失效目录提示“文件夹不存在” |
| F-29 | 图片直方图 | 信息面板显示 R/G/B/luma 256 档直方图；解码/概览时计算一次并随 `ViewerImage` 缓存；仅静态图，GIF/视频不显示 |
| F-30 | 全屏信息叠加 | 全屏且信息面板关闭时在左下角显示文件名、序号/总数、尺寸、大小与 EXIF 摘要；默认开启，可在设置关闭 |
| F-31 | 滚轮行为模式 | 默认“缩放”保持原手感；“翻页”模式滚轮切换上一张/下一张，`Ctrl/Cmd+滚轮` 仍缩放；阈值 50px 累计 |
| F-32 | 查看器/浏览器快捷键 | 查看器：`Home/End`、`PgUp/PgDn`、`Alt+←/→` 同级文件夹（本地、自然排序、循环）、`A` 原始像素、`B` 适应窗口、`L` 逆时针旋转、`E` 外部编辑器；浏览器：`Ctrl+C/X/V` 应用内复制/剪切/粘贴、`Ctrl+Shift+N` 新建文件夹 |
| F-33 | 幻灯片随机与淡入 | 可选随机顺序（不重复当前图，袋内洗牌）；自动切换约 220ms 从画布底色淡入；手动翻图不淡入；不做交叉淡化/音乐/多转场 |
| F-34 | 外部编辑器 | 设置页管理多组“名称 + 命令 + 参数模板”；占位符 `{path}`/`{name}`/`{dir}`，空模板自动传文件路径，模板无占位符时末尾追加路径；右键子菜单与 `E` 快捷键；不经过 shell，仅本地文件 |
| F-35 | 新建文件夹与复制粘贴 | 工具栏 `…`/右键菜单/快捷键入口；新建一级本地文件夹并校验名称；应用内会话剪贴板复制/剪切本地文件与目录并粘贴到当前目录；同路径/目录粘进自身/批内同名自动跳过；目标已存在时“跳过冲突/覆盖/取消”，后台线程执行并 toast 汇总 |

---

## 3. 非功能需求

| 项目 | 要求/现状 |
|---|---|
| 启动时间 | 实测 ~0.3s 到窗口可见(Windows release) |
| 内存占用 | 实测 ~144MB 工作集(含缩略图纹理缓存) |
| 缩略图解码 | 3000×2000 PNG ≈20ms;6000×4000 JPEG ≈78ms(进程内实测) |
| 解码并发 | 4 个并行解码 worker + 独立预览/视频线程 |
| 磁盘缓存 | SQLite 持久化,避免重复解码 |
| 二进制体积 | Windows release 约 13.4MB(含 LTO;egui 0.38 + glow + resvg + 文件操作依赖) |
| 跨平台 | Windows / macOS / Linux;无运行时依赖(视频需系统 FFmpeg) |

---

## 4. 系统架构

### 4.1 总体结构

```
┌────────────────────────────── egui / eframe 渲染层 ──────────────────────────────┐
│  MainWindow: 顶栏 / 功能栏 / 面包屑 / 左侧目录树 / 缩略图网格 / 预览面板 / 底部条 │
└───────────────────────────────┬────────────────────────────────────────────────┘
                                 │ 事件(UI 请求) / 状态(self 数据)
┌───────────────────────────────▼────────────────────────────────────────────────┐
│                              ImageBrowser(App 主状态)                           │
│  current_dir / view_files / view_dirs / thumbs / previews / gif / video / ...    │
└───┬──────────┬─────────────┬──────────────┬──────────────┬──────────────────────┘
    │          │             │              │              │
    ▼          ▼             ▼              ▼              ▼
 目录列举    缩略图 worker  预览 worker   视频 worker    压缩包解码
 (同步)     (4 线程)       (1 线程)      (1 线程)      (同步/内存)
```

### 4.2 线程与通道模型

| 线程 | 职责 | 通信 |
|---|---|---|
| 主线程(egui) | 渲染、交互、接收解码结果、上传 GPU 纹理 | — |
| 缩略图 worker ×4 | `cache_or_decode_thumb`(查缓存/解码/写缓存) | `Work` → `WorkResult` |
| 预览 worker ×1 | `decode_preview`(大图预览解码) | `PathBuf` → `Preview` |
| 视频 worker ×1 | `ffmpeg` 子进程帧读取、seek、定时投递 | `VideoCmd` → `VideoEvent` |
| GIF 解码 | 复用缩略图 worker(`Work::Gif`) | 帧序列 |
| 管道读取线程 ×N | 视频解码帧字节流 | `VideoCmd` 通道 |

- 所有通道使用 `crossbeam-channel`(MPMC 无界)。
- 主线程按帧轮询通道,每帧限制处理量(缩略图 16/帧、预览 8/帧)保证帧率稳定。
- 后台任务未完成时调用 `ctx.request_repaint()` 维持渲染,避免 egui 空闲停帧。

### 4.3 数据流(缩略图)

```
网格可见项 → request_thumbs → Work::Thumb(path)
  → worker: ThumbDb.lookup(sha256(path)) 命中?→ PNG 解码
  → 未命中 → decode_thumb → PNG 编码 → ThumbDb.upsert
  → WorkResult::Thumb → 主线程 load_texture → 网格显示
```

---

## 5. 模块设计

### 5.1 路径与虚拟路径

- 文件系统路径:普通 `PathBuf`。
- **压缩包内条目**用虚拟路径 `压缩包路径!/内部路径` 表示,例如 `C:\a.zip!/sub/img.png`。
- `split_archive` 解析 `!/` 分隔;文件系统与压缩包统一由 `refresh_dir` 分发。
- 目录集合(`view_dirs`)与文件集合(`view_files`)合并进网格显示。

### 5.2 缩略图缓存(SQLite)

- 位置:`%APPDATA%/PikoViewer/thumb_cache.db`(Windows)。
- 表结构:

```sql
CREATE TABLE IF NOT EXISTS thumb_cache (
    hash  TEXT PRIMARY KEY,   -- SHA-256(canonical path) 十六进制
    path  TEXT NOT NULL UNIQUE,
    data  BLOB NOT NULL,      -- PNG 字节
    mtime INTEGER NOT NULL,   -- 源文件修改时间(ns)
    size  INTEGER NOT NULL,   -- 源文件大小
    tsize INTEGER NOT NULL    -- 缩略图边长(版本兼容)
);
```

- **失效策略**:读取时校验源文件 mtime+size+tsize,任一不符即重新生成(优于 McViewerKt 的无失效设计)。
- 压缩包内条目不落磁盘缓存(无稳定 mtime),直接内存解码。
- 内存层:`thumbs` LRU(上限 300),淘汰最旧条目而非整体清空。

### 5.3 图片解码

- 解码:`image::open`(fs)或 `image::load_from_memory`(压缩包)。
- 缩略图缩放:`thumbnail()`(快速阶梯降采样),目标最长边 224px,保持比例。
- 预览:`decode_preview` 最长边 900px。
- 大图:`decode_full` 原分辨率,单图查看时加载。

### 5.4 系统文件过滤

按平台组合以下规则(目录树与网格一致应用):
1. **Windows**:文件属性 HIDDEN/SYSTEM;黑名单 `$RECYCLE.BIN`、`System Volume Information`、`pagefile.sys`、`desktop.ini`、`Thumbs.db` 等。
2. **macOS/Linux**:点文件(`.` 开头);macOS 垃圾/Spotlight 目录等;`lost+found` 等。
3. 跨平台黑名单统一按大写比对。

### 5.5 视频(FFmpeg 子进程)

- **探测**:`ffprobe` 输出 JSON,解析宽高/帧率/时长(无 serde,字符串解析)。
- **帧读取**:`ffmpeg -i <file> -an -f rawvideo -pix_fmt rgba -vf scale=W:H pipe:1`,管道读线程按块读入,按帧长(w×h×4)组装。
- **播放节奏**:worker 按帧率 `sleep(1000/fps/2)` 投递。
- **Seek**:杀死当前进程,以 `-ss <t>` 重启并定位到目标帧。
- **分辨率保护**:长边 >1280 时等比缩放。

### 5.6 GIF

- `GifDecoder::into_frames()` 解码全部帧 + 每帧延迟(最小 100ms)。
- 超大帧降采样 ≤1000px;总内存上限 128MB;帧数上限 300。
- 播放:主线程按累计耗时推进帧索引,`request_repaint_after` 调度下一帧。

### 5.7 压缩包

- **zip**:`zip::ZipArchive`;条目名统一 `replace('\\', "/")` 以兼容两种分隔符。
- **7z**:`SevenZReader`;列目录用 `reader.archive().files`(仅元数据,不解压);读文件用 `for_each_entries` 定位条目。
- **tar 家族**:`tar` + 纯 Rust gzip/bzip2/xz 解码器;条目名归一化（`\`→`/`、去除 `./` 与 NUL、拒绝 `..`）;仅普通文件/目录可见，符号链接等跳过;压缩 tar 按请求顺序流式扫描。
- 嵌套压缩包:外层条目的字节读入内存后再次 `ZipArchive::new(Cursor)` / `SevenZReader` / tar reader。
- 包内支持图片与 GIF；压缩包内视频、加密压缩包暂不支持。

### 5.8 UI 主题

- 浅色浏览界面：单行工具栏（导航/面包屑/搜索/排序/尺寸/更多）+ 左侧快速访问与目录树 + 中间无卡片缩略图网格 + 右侧预览与信息栏；中文界面。
- 深色看图界面：深色画布、浮动控制条、虚拟化胶片条、失焦/加载/失败占位与 Toast。
- 设计 token 集中在 `src/ui/tokens.rs`(颜色/间距/圆角/字阶),对比度单测覆盖正文与次要文本。
- 图标:启动时用 `resvg` 将 SVG 栅格化为 80px 纹理(工具栏显示 20px),避免小尺寸模糊。
- CJK 字体:内嵌 Sarasa Gothic SC Regular 的 OFL-1.1 子集(`PikoViewer UI`,编译期 `include_bytes!`,覆盖 GB2312 与当前界面文案)作为默认 Proportional 字体,生僻字与缺字回退到系统字体(Windows msyh/simhei、macOS PingFang、Linux Noto/WQY 等,由 `ab_glyph` 校验可用性)。设置项 `ui_font` 可选内置子集(`bundled`)、系统默认(`system`)或数据目录 `fonts/` 下的自定义 `.ttf/.otf` 文件(`{"custom":"文件名"}`);自定义失败保留选择并回退内置子集且显示警告，缺字回退顺序为自定义 → 内置子集 → 系统 CJK。字号通过 `font_scale`(85%–150%,默认 110%)缩放,可在设置页实时调节并持久化。

---

## 6. 构建与运行

### 6.1 依赖

- Rust 工具链(stable, edition 2024)。
- **视频功能需 FFmpeg**:可通过 `FFMPEG_DIR` 环境变量指向 FFmpeg 安装目录(含 `bin/ffmpeg.exe`、`bin/ffprobe.exe`),或放入系统 PATH。无 FFmpeg 时图片/压缩包功能不受影响,视频功能降级。

### 6.2 构建

```bash
cargo build --release        # 发布构建(LTO)
cargo run  [目录]            # 开发运行,可选起始目录
cargo run --release -- <目录>  # 发布运行指定目录
```

### 6.3 命令行

| 参数 | 说明 |
|---|---|
| `[path]` | 起始浏览目录(缺省为 `~/Pictures`) |
| `--debug` | 启用调试日志,写入 `%TEMP%/PikoViewer_debug.log` |

---

## 7. 调试日志

- 日志文件:`%TEMP%/PikoViewer_debug.log`(跨平台为系统临时目录)。
- 开启方式:`--debug` 命令行参数。
- 记录内容(带时间戳):应用启动/初始化、目录刷新、导航、压缩包进入、GIF/视频打开、后台解码 worker 异常。
- **worker 线程 panic 始终记录**(不受 `--debug` 控制),便于定位后台崩溃。

---

## 8. 已知限制

1. 视频依赖外部 FFmpeg,需在目标机器配置。
2. 压缩包内不支持视频与加密包；压缩包内 GIF 已支持。
3. 大压缩包(数 GB)列目录需读中央目录,内存占用较高；压缩 tar 不支持随机访问，需从头流式解压扫描。
4. 目录树支持本地文件系统与已连接的 SMB 共享;压缩包内用网格中的目录项导航。
5. 远程连接（SMB/WebDAV/SFTP）已保存连接的密码存入系统凭据库（Windows 凭据管理器 / macOS 钥匙串 / Linux Secret Service）；Linux 无 Secret Service 时无法保存密码；远程压缩包、远程递归搜索/自动监听暂不支持，远程视频需下载到缓存目录后播放。
6. Windows 上需注意系统"应用控制策略"(Device Guard)可能拦截新编译的未签名可执行文件。

---

## 9. 未来扩展(建议)

> 改版实施计划见 `docs/PikoViewer-revamp-plan.md`；以下为原规划条目状态（截至 0.9.x）：

1. [已完成] 阶段 1：缩略图负缓存/调度、压缩包服务线程、解码上限、视频/GIF 修复；GIF 内存上限 128MB。
2. [已完成] 阶段 2：EXIF 方向与元数据、光标锚点缩放/拖拽平移、沉浸式看图、全屏、胶片条虚拟化、设置持久化。
3. [已完成] 阶段 3：右键菜单、删除/重命名/多选、拖入、递归搜索、文件监听。
4. [已完成] 阶段 4：单行工具栏、右侧信息栏、双主题（浅色浏览 + 深色看图）、网格尺寸档 112/144/176。
5. [已完成] 视频音频播放（cpal 输出 + FFmpeg 解码）。
6. [部分完成] 压缩包内 GIF 已支持（zip/7z/tar 家族）；压缩包内视频暂不做。
7. [部分完成] 超大图分块加载、SVG/ICO 已支持；HEIC/AVIF/RAW 暂缓。
8. [待做] 安装包、文件关联、单实例、文件拖出。

---

## 10. 版本记录

| 版本 | 日期 | 变更 |
|---|---|---|
| 0.1.0 | 2026-08-25 | 首个完整版本:浏览、查看、GIF、视频、压缩包、SQLite 缓存、现代 UI |
| 0.2.0-dev | 2026-12-14 | M0 工程基线:模块拆分、单测、egui 0.29 → 0.38(glow)、resvg 图标、设计 token |
| 0.3.0-dev | 2026-12-14 | M1–M4:异步扫描与归档服务、EXIF/大图保护、查看器交互与胶片条、文件操作、递归搜索、中文界面与布局重做 |
| 0.9.0 | 2026-12-16 | 更名为微图 PikoViewer、SMB/Samba 多路径浏览与管理、独立设置页、多语言（zh-CN/en + 自定义语言包）、便携模式、新品牌 logo、中英文 README 与 Apache-2.0/三方许可合规 |
| 1.0.0 | 2026-12-21 | 正式版：统一远程连接（SMB/WebDAV/SFTP）与 SFTP known_hosts/TOFU 校验、跨平台 6 包发布工作流、文档与质量门收口 |
