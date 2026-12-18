<div align="center">

<img src="docs/public/icon.png" width="128" height="128" alt="">

# snout

**嗅出是谁吃掉了你的磁盘。**

macOS 上的树图（treemap）磁盘空间分析器——轻量、快速、高性能：用 GPU 渲染，默认无痕。

单个可执行文件，约 13 MB · 每秒最多 50 万个文件和目录 · 扫描时每帧约 2 ms · 不留痕迹

[![CI](https://github.com/sanbuphy/snout/actions/workflows/ci.yml/badge.svg)](https://github.com/sanbuphy/snout/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-22a41a.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-macOS-111111.svg)](#安装)
[![Release](https://img.shields.io/github/v/release/sanbuphy/snout?label=download)](https://github.com/sanbuphy/snout/releases)
[![Documentation](https://img.shields.io/badge/documentation-online-0071e3.svg)](https://sanbuphy.github.io/snout/zh-CN/)

[English](README.md) · [中文说明](README.zh-CN.md)

</div>

![整块磁盘边读边铺开](docs/gif/scan.gif)

每个文件都是一个矩形，面积等于它**实际占用的磁盘空间**。谁大谁显眼。点一下就能钻进去，
通常两次点击就能找到罪魁祸首。

动图就是真实的界面，按它本来的速度播放，盘是 snout 自己的演示盘：368,033 个文件、
67,688 个目录，全部在内存里现编（`snout --demo`），不在任何人的 Mac 上。

窗口按 macOS 自己的规矩来搭：顶部是统一工具栏，中间放当前路径；左侧是源列表侧栏；
字体、图标（SF Symbols）和强调色都取自系统——你在「系统设置」里选什么颜色，它就是什么颜色。
深色浅色跟随系统。

[为什么再造一个](#为什么再造一个) · [安装](#安装) · [功能](#功能) · [鼠标与键盘](#鼠标与键盘) · [有多准](#有多准) · [有多快](#有多快) · [隐私](#隐私) · [常见问题](#常见问题) · [文档](#文档) · [参与开发](#参与开发) · [许可](#许可)

## 为什么再造一个

好用的磁盘分析工具不少：SpaceSniffer、WinDirStat 只有 Windows 版，DaisyDisk 很漂亮但闭源。
snout 想做的是那个 **Apple Silicon 原生、开源、不留痕迹** 的选择：不写日志、不留历史、
不存设置、不联网。

名字说的就是它做的事：snout 是口鼻，嗅出藏着的东西——在这里，嗅出是谁占着空间。

| | |
|---|---|
| **轻量** | 一个约 13 MB 的可执行文件，别的什么都没有：没有依赖、没有安装程序、没有后台服务 |
| **快** | 每秒约 50 万个文件和目录，整盘几秒扫完；扫描过程中地图照样跟得上 |
| **准** | 字节总数与 `du -l` 一致，每次发版前都会核对 |
| **GPU 渲染** | 地图用 Metal（经 wgpu）绘制，缩放是动画而不是重画 |
| **原生** | 系统字体、SF Symbols、你选的强调色；深浅外观跟随系统。地图另有七套主题 |
| **无痕** | 不主动留下任何东西 |
| **安全** | 删除走废纸篓并且先确认，直接调用系统 API，不操纵 Finder；打开文件也会先问 |
| **免费** | MIT 许可。没有账号，没有弹窗 |

### snout 和别的工具

以下是写下这段话时各家的情况；更多以各家自己的网站为准。

| | 运行在 | 价格 | 源码 | 看到的是什么 |
|---|---|---|---|---|
| **snout** | macOS | 免费 | 开源，MIT | 树图 |
| [DaisyDisk](https://daisydiskapp.com/) | macOS | 收费 | 闭源 | 向日葵式的环图 |
| [GrandPerspective](https://sourceforge.net/projects/grandperspectiv/) | macOS | 免费 | 开源 | 树图 |
| [OmniDiskSweeper](https://www.omnigroup.com/omnidisksweeper/) | macOS | 免费 | 闭源 | 列表，大的在前 |
| [ncdu](https://dev.yorhel.nl/ncdu) | macOS、Linux 等，在终端里 | 免费 | 开源 | 文字排的列表 |
| [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/)、[WinDirStat](https://windirstat.net/)、[WizTree](https://antibody-software.com/wiztree/) | Windows | 免费 | 部分开源 | 树图 |
| *关于本机 → 储存空间* | macOS | 系统自带 | — | 按类别，看不细 |

## 安装

需要 macOS 12 或更高版本。

**下载**：在 [Releases](https://github.com/sanbuphy/snout/releases) 取 `snout-macos-arm64.zip`
（Apple Silicon）或 `snout-macos-x86_64.zip`（Intel），解压后把 `snout.app` 放进「应用程序」。
应用没有经过公证，macOS 第一次会拦：在应用上点右键选「打开」一次即可
（或执行 `xattr -cr /Applications/snout.app`）。每个版本都由仓库自己的
[Release 工作流](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
从标签构建，并附有 `SHA256SUMS`。

**核对与更新**：两条命令能确认下载到的是项目自己的文件——见
[版本与更新](https://sanbuphy.github.io/snout/zh-CN/reference/releases)。更新时把新的 `snout.app` 替换掉旧的那个：
没有什么要带过去。

**自己编译**：需要 Xcode 或命令行工具，以及 [Rust](https://rustup.rs)（1.95 或更高版本）。

```sh
git clone https://github.com/sanbuphy/snout
cd snout
cargo build --release
./target/release/snout            # 单个可执行文件，没有其它依赖
scripts/make-app.sh               # 或者打包成 target/dist/snout.app
```

已在 Apple Silicon、macOS 26 与 27 上测试。Intel 版由发布工作流在 Intel 的 macOS
运行器上构建并测试，但还没有在真实的 Intel Mac 上确认过——欢迎反馈。
哪里验证过、由谁验证，见[兼容性](https://sanbuphy.github.io/snout/zh-CN/reference/compatibility)。

## 功能

下面的动图和截图都是真实的界面，录在一块演示盘上——snout 在内存里现编的一整台
「用得很久的 Mac」（`snout --demo`）。里面每个名字都是编的，所以图里不会出现你的任何文件。

### 缩放而不是跳转

![点进两级目录，再按两次 ⌘↑ 退出来](docs/gif/zoom.gif)

点目录钻进去——或者悬停后按 `⌘↓`；`Esc` 或 `⌘↑` 出来，`⌘[` / `⌘]` 前进后退；旧地图动画过渡到新地图，不会迷路。

### 边打字边搜

![搜 vmdk：结果按大小排列，地图上的命中项描边，按 Enter 跳到最大的一个](docs/gif/search.gif)

`⌘F`，不区分大小写，按大小排序；屏幕上的每个命中项描一圈琥珀色，`Enter` 跳到最大的那个，`Esc` 清空搜索。

### 移到废纸篓，先确认

![右键菜单、确认框，然后地图原地更新](docs/gif/trash.gif)

右键：快速查看、打开、在 Finder 中显示、拷贝、拷贝路径、移到废纸篓…。删除走废纸篓并且先确认——
按 `⌘⌫` 也是先问——地图原地更新，不用重新扫描；打开文件也会先问。

### 内容列表

![一个有 2,294 项的缓存目录，按列表排](docs/gif/list.gif)

任何目录都能切成可排序的列表——上万行缓存文件读成表格更清楚。

### 文件类型

![点图例里的 Video，所有视频文件被高亮](docs/gif/types.gif)

地图下方的图例，点 *Video* 高亮所有视频文件，再点一次取消。

### 主题

地图和强调色有七套配色，在 `…` 菜单的 **Theme** 里。点一下就换——地图在菜单后面当场变色，
菜单不关，方便接着试下一套——哪一套都不保存。**System** 是 snout 一直以来的样子：你选的
强调色，每种文件一种颜色。**Pastel** 和 **Vivid** 沿用这些色相，一个更柔，一个更艳。
**Ocean**、**Autumn**、**Berry** 和 **Graphite** 各有自己的颜色，也各有自己的强调色。

<p>
<img src="docs/screenshots/dark-ocean.png" alt="演示盘，Ocean 主题" width="49%">
<img src="docs/screenshots/dark-autumn.png" alt="演示盘，Autumn 主题" width="49%">
<img src="docs/screenshots/dark-berry.png" alt="演示盘，Berry 主题" width="49%">
<img src="docs/screenshots/dark-graphite.png" alt="演示盘，Graphite 主题" width="49%">
</p>

<p align="center"><sub>Ocean · Autumn · Berry · Graphite——每一套也都有浅色外观的版本。</sub></p>

### 还有

- **读得清的树图**：squarified 布局，目录带标题栏，名字只在放得下的格子里出现，
  太小的兄弟项合并成一块点阵而不是一片噪点；悬停点阵块可看里面都有什么。
- **一次看多个位置**：主目录、`/Applications`、U 盘并排扫描，各自显示所在卷的占用率。
- **剩余空间也是图的一部分**：整盘扫描时，未用空间按真实比例画成斜纹块。
- **最大的文件**：所有扫描结果里最大的 50 个文件，点一下在地图上定位。
- **显示选项**在工具栏的 `…` 菜单里：是否显示文件、剩余空间、外观、主题，以及小到什么程度的项合并成点阵块。
  改动立刻生效，也从不保存。
- **像 macOS 自己的应用**：系统字体、SF Symbols、「系统设置」里选的强调色；深色浅色跟随系统。
- **各种文字的文件名**：中文、日文、韩文按需加载系统字体。
- **无界面模式**，给脚本和 SSH 用：`snout --headless ~/Library`。

<p>
<img src="docs/screenshots/light-overview.png" alt="整块磁盘的树图，浅色模式" width="49%">
<img src="docs/screenshots/dark-options.png" alt="显示选项菜单" width="49%">
</p>

<p>
<img src="docs/screenshots/light-menu.png" alt="浅色模式下的右键菜单" width="49%">
<img src="docs/screenshots/dark-trash.png" alt="移到废纸篓前先确认" width="49%">
</p>

在演示盘上，「快速查看」「打开」「在 Finder 中显示」「拷贝」是灰的：并没有这样的文件可看、可打开、可显示、可拷贝。

## 鼠标与键盘

| 操作 | 方式 |
|---|---|
| 进入文件夹 | 点它，或指针、键盘落在它上面时按 `Enter` 或 `⌘↓` |
| 不用鼠标 | `Tab` 把键盘带到地图上；`←` `→` `↑` `↓` 一格一格地走，按键都作用在带光环的那一格上。再按 `Tab` 走得到侧栏、工具栏和图例的每一个按钮和行，带焦点环，`Enter` 按下它。状态栏写着键盘在哪一格；右键菜单用 `⌃⏎` 打开 |
| 回答对话框 | `Enter` 或 `Space` 选中键盘所在的按钮；`Tab`、`←`、`→` 移动；`Esc` 取消。废纸篓对话框里，键盘一开始落在 **Cancel** 上 |
| 返回上级 | `Esc`、`Backspace`、`⌘↑` |
| 前进 / 后退 | `⌘[`、`⌘]`、`⌥←`、`⌥→`，或工具栏按钮；在搜索框里打字时 `⌘[` / `⌘]` 照样可用 |
| 搜索 | `⌘F` 后输入；`Enter` 跳到最大的匹配项；`Esc` 清空搜索 |
| 快速查看 | 指针或键盘落在文件、目录上时按 `Space` |
| 拷贝 | 指针或键盘落在它上面时按 `⌘C`；`⌥⌘C` 拷贝路径 |
| 显示 / 隐藏侧栏 | `⌃⌘S`，和 Finder 用的是同一个 |
| 菜单栏 | **snout** · **File** · **Edit** · **View** · **Window** · **Help**——显示选项在 View 里也有 |
| 打开文件 | 双击，或指针、键盘落在它上面时按 `Enter`——会先问 |
| 操作菜单 | 右键，或指针、键盘落在它上面时按 `⌃⏎`：快速查看、打开、在 Finder 中显示、拷贝、拷贝路径、移到废纸篓… |
| 列出一个目录里有什么 | 指针或键盘落在它上面时按 `⌘2`；然后 `↓` `↑` 在行间走，`Enter` 进去，`Tab` 到排序和 *Back* |
| 在 Finder 里显示 | 指针或键盘落在它上面时按 `⇧⌘R` |
| 移到废纸篓 | 右键 → Move to Trash…，或指针、键盘落在它上面时按 `⌘⌫`——会先问 |
| 重新扫描 | `⌘R` |
| 停止扫描 | 状态栏里的 **Stop**，或 File → Stop Scan |
| 重扫或移除单个位置 | 鼠标悬停侧栏里它的那一行，点 ↻ 或 ✕ |
| 扫描新位置 | 把文件夹拖进窗口任意位置，或在侧栏选择 |
| 看点阵块里有什么 | 悬停 |

## 有多准

大小按**实际分配的块**（`blocks × 512`）计算，不是逻辑大小——也就是 `du` 打印的那个数，
磁盘满了时真正算数的那个数。发布工作流在发布任何东西之前，会先和 `du -l`
逐字节核对（`scripts/accuracy.sh`）。各花的时间，取一次核对的结果：

| 目录 | 文件 + 目录数 | `du -l` | snout | snout（`SNOUT_WALKER=jwalk`） |
|---|---:|---:|---:|---:|
| `/Applications`（含 Xcode） | 960,810 | 17.75 s | **1.89 s** | 6.99 s |
| 一棵测试树，366 GiB 的 APFS 克隆 | 481,471 | 11.34 s | **1.16 s** | 3.66 s |
| `/System/Library` | 475,429 | 8.20 s | **1.40 s** | 3.59 s |

每一项的字节总数都与 `du -l` 完全一致，两种扫描器都是。用 0.2.0 在一台 Apple M4、
macOS 27 上测得，缓存是热的；冷缓存和机械盘会更慢。

有几点和 `du` 保持一致，是有意的：

- **硬链接**按路径各算一次（相当于 `du -l`）：一个文件在三处出现，三处都显示完整大小。
- **APFS 克隆与快照**各自显示完整大小，因为文件系统就是这么报告的：一个 1 GB 文件的
  两个克隆显示为 2 GB，删掉一个并不会腾出空间。
- **Firmlink** 只走一次：整盘扫描时 `/Users` 和 `/System/Volumes/Data/Users` 是同一批文件，只计一次。
- **符号链接**从不跟随，也不计大小，和 `du` 一样。
- macOS 保护起来的目录（`~/Library/Mail`、Time Machine 备份、别的用户的主目录）需要
  **完全磁盘访问权限**才能读：在「系统设置 → 隐私与安全性」里授给你的终端（或 snout.app）。
  读不到的目录会被计数并显示在状态栏。

## 有多快

读目录的是一小队线程，界面线程同时把已经到的部分画出来，每帧只花几毫秒，不等扫描结束。
`snout --bench PATH` 可以量：带 `--headless` 时在离屏量，否则开一个真实窗口，
自己完成打开、扫描、缩放、关闭。Apple M4（十核），深色外观，屏幕上的真实窗口，每棵树各扫三次：

| 扫描填充地图期间的每一帧 | 测试树，481,471 项 | `/System/Library`，475,187 项 |
|---|---:|---:|
| 平均 | **2.2 ms** | **2.3 ms** |
| 95 分位 | **3.8 ms** | **4.1 ms** |
| 最差的一帧 | **7.2 ms** | **8.4 ms** |
| 超过 120 Hz 屏幕一次刷新的帧 | 562 帧中 0 帧 | 642 帧中 1 帧 |

这里的一帧指应用自己在这一帧里做的事——应用扫描送来的批次，再画出来——
而 120 Hz 屏幕一帧只给 8.3 ms。

例外是地图首次出现的那六帧：格子从无到有排布出来，测试树上最重的一帧可达 17 ms，
`/System/Library` 上 25 ms，六次扫描里每一次都有一两帧超一次刷新。启动后 0.11–0.14 秒
窗口就完整地出现在屏幕上。扫描完成后，静止时一帧约半毫秒，指针在地图上移动时 0.6 ms，
缩放动画 0.7 ms，什么都没变的时候不重绘。

离屏的进程拿不到 macOS 给屏幕上窗口的那份优先级，各版本的同口径对比也在离屏：
扫描期间的一帧在 0.1.1 是平均 9.0 ms（95 分位 22.9，最差 93），之后降到 4.9（13，24–49），
界面迁到 egui 0.38 以后是 6.3（18，25–49）：文字换了一套更新的引擎来排版和绘制，
扫描期间放得下的帧也少了，每一帧应用的树更多。屏幕上的真实窗口里就是上面的 2.2 ms。
读目录和以前一样快：测试树 1.2–1.6 秒，`/Applications` 的 96.1 万项 3.3 秒。树占的内存也比以前少：
`/System/Library` 的 47.5 万项里有 16.5 万个目录，现在占 84 MiB，之前是 103。

## 隐私

snout **从不**写日志、历史、最近打开列表或设置文件，也**从不**联网。关掉窗口就什么都不剩。
唯一的痕迹是你主动要求的：你移进废纸篓的文件、你选择打开的文件。

为了看起来像 macOS 自己的应用，它会读系统自带的字体文件，并向 macOS 询问颜色和图标；
除了你扫描的目录之外，它不会自己去打开别的文件。

演示盘（`--demo`）是在内存里现编的：不为它读硬盘，在它上面做的任何操作——包括
「移到废纸篓」——都不会碰任何文件。

移到废纸篓直接调用系统 API：snout 不会去操纵 Finder，所以 macOS 不会弹「想要控制 Finder」
的授权框，文件路径也不会交给别的进程。

`SNOUT_DEBUG=1` 会在运行时打开 stderr 诊断输出。默认关闭；打开后它会打印你扫描的路径，
贴到别处之前先看一眼。

它能对一台 Mac 做什么、不能做什么，向 macOS 要什么，以及在哪里报告漏洞：
见[安全](https://sanbuphy.github.io/snout/zh-CN/reference/security)。政策在 [SECURITY.md](SECURITY.md) 里。

## 无界面模式

```console
$ snout --headless DemoDisk
Scanning DemoDisk ...
  410,277 files, 71,194 folders, 365.6 GiB (392,522,465,280 bytes) on disk
  0 unreadable, 0 duplicate mounts skipped, 0 dropped
  finished in 1.22s  (396,272 entries/s)
  breakdown:
  ████████████████████████  288.7 GiB   79.0%  Users/
  ███   31.9 GiB    8.7%  Applications/
  ██   15.4 GiB    4.2%  System/
  █   11.7 GiB    3.2%  Library/
  █   10.0 GiB    2.7%  opt/
  █    3.9 GiB    1.1%  private/
```

这里的 `DemoDisk` 是一棵*测试树*：真实的文件，由 `scripts/demo_tree.py` 用 APFS 克隆搭成，
给自测和性能测量用；它不是 `--demo` 在内存里现编的那块盘。换任何目录都行。

每个选项、退出状态和环境变量，见[命令行](https://sanbuphy.github.io/snout/zh-CN/reference/cli)。

## 先拿一块演示盘试试

还不想指向自己的文件？让 snout 打开一块在内存里现编的盘：一台用得很久的 Mac 该有的
文件和目录——Xcode、各种缓存、照片图库、虚拟机、几个中文和日文目录名——名字全是编的，
也不从硬盘读任何东西。

```sh
./target/release/snout --demo
```

在它上面一切照常，只有一点不同：什么都不会离开它。「移到废纸篓」只是把文件从地图上拿掉，
你的 Mac 上什么都没动；「快速查看」「打开」「在 Finder 中显示」「拷贝」是灰的，因为并没有
这样的文件。这个窗口只显示这块盘——把文件夹拖上去，它会告诉你这一点。

## 常见问题

- **macOS 说打不开 snout，或者说它已损坏。** 应用没有经过公证，所以 macOS 会拦一次：
  点右键，「打开」。说「已损坏」的，是被「归档实用工具」以外的工具解压过。
  怎么办见[出问题时](https://sanbuphy.github.io/snout/zh-CN/reference/troubleshooting)。
- **有目录是空的，或者总数偏少。** macOS 把一些目录留给了自己，它们需要
  **完全磁盘访问权限**——见[扫描](https://sanbuphy.github.io/snout/zh-CN/guide/scanning)。
- **为什么有个数字和 Finder 的不一样？** Finder 给的是逻辑大小，snout 给的是文件在磁盘上
  占用的块——见[大小是怎么算的](https://sanbuphy.github.io/snout/zh-CN/reference/sizes)。
- **设置在哪里？** 没有设置，这是有意的：什么都不留下。
- **Intel Mac 呢？** 有 Intel 版，但还没有在真实的 Intel Mac 上确认过——欢迎反馈。
- **怎么删掉它？** 把 `snout.app` 放进废纸篓。就这些。
- **不用鼠标，或者用旁白（VoiceOver）？** 地图能用键盘走——`Tab`、方向键——`Tab`
  接着走过侧栏、工具栏和图例的每一个按钮和行，都带焦点环，`Enter` 或 `Space` 按下；
  右键菜单用 `⌃⏎` 打开，找一个文件、看一眼、打开、列出内容、在 Finder 里显示、移到
  废纸篓都不用指针，内容列表也能用键盘走。窗口是 snout 自己画的一幅图，里面的每一个
  控件都为 VoiceOver 起了名字——地图是最大的五十格组成的一张列表，状态栏会读出来——
  不过还没有用 VoiceOver 的人试过。
  [无障碍](https://sanbuphy.github.io/snout/zh-CN/reference/accessibility)写清了有什么，
  缺的记在上面。

更多见[常见问题](https://sanbuphy.github.io/snout/zh-CN/reference/faq)；别的想问的，到
[Discussions](https://github.com/sanbuphy/snout/discussions) 里问。

## 文档

关于 snout 的一切都写在 [**sanbuphy.github.io/snout**](https://sanbuphy.github.io/snout/zh-CN/)，
有英文，也有中文：

- **使用指南**——每一项功能，配上动图：地图、缩放、搜索、内容列表、文件类型、腾出空间、演示盘
- **参考**——命令行、全部快捷键和菜单、大小是怎么算的、每一种文件类型、有多快、内置的每一个数字、
  为了隐私它碰了什么、为了安全它能做什么不能做什么、能在哪里运行、版本与更新、常见问题，
  以及出问题时怎么办
- **参与贡献**——项目的规矩、架构、约定、测试、*让 snout 更快*、项目怎么治理，
  以及移植到 **Windows 或 Linux** 需要做什么

## 参与开发

```sh
cargo test --release             # 单元测试
python3 scripts/selftest.py      # 驱动真实界面：100 多项检查 + 截图
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
./target/release/snout --bench DemoDisk   # 量一帧的代价；加 --headless 在离屏量
python3 scripts/make-pictures.py    # 录这个页面里的动图和截图，在演示盘上（需要 Pillow）
cd docs && npm ci && npm run docs:dev    # 文档站，在 http://localhost:5173/snout/
```

`scripts/selftest.py` 会在临时目录里建一块小的演示盘，让应用以深色和浅色模式各跑两遍：
一遍**不开窗口**，用真实的点击、右键、双击和按键经由界面库自己的输入管线来操作——
不需要窗口，也不需要屏幕录制权限，CI 每次改动跑的就是这一遍；一遍**开着窗口**，
把每一步的截图存到 `target/selftest/`。两遍都会走完扫描、缩放、搜索、右键菜单、
两个确认框、两次真实的「移到废纸篓」、内容列表、一次重新扫描和一次移除位置。
开窗口的那一趟最后会像点红色按钮那样关掉窗口，五秒后程序若还在运行就判失败——
「关掉窗口就什么都不剩」靠的就是这个。每一趟都会把演示盘里的两个文件
移进废纸篓，验证完立刻原样放回，不留任何东西。只跑不开窗口的那一遍：
`snout --selftest --headless DemoDisk`。

`scripts/make-pictures.py` 生成这个页面里的动图和截图，全部在演示盘上。
`snout --showcase zoom --demo` 让应用在自己的窗口里把某一项功能演一遍——指针、点击的涟漪、
按键提示都是它自己画的，不向系统发送任何输入；脚本只录这个窗口（屏幕上别的都不录），
写进 `docs/gif/` 和 `docs/screenshots/`。

### 扫描是怎么做的

在 macOS 上，snout 用 `getattrlistbulk` 一次读一整个目录：一次系统调用就拿到每一项的
名称、类型和已分配大小，而 `stat` 要每个文件调一次。一小队工作线程——每核一个——
遍历目录树，结果按到达的先后应用，每帧只应用有限的一部分，所以地图边读边铺开，
也不拖住界面。jwalk 引擎（`SNOUT_WALKER=jwalk`）是可移植的后备。
项目的规矩写在 [CONTRIBUTING.md](CONTRIBUTING.md) 里。

### 环境变量

| 变量 | 作用 |
|---|---|
| `SNOUT_DEBUG=1` | 在 stderr 输出诊断信息（默认关闭） |
| `SNOUT_WALKER=jwalk` | 用可移植的扫描器代替 `getattrlistbulk` |
| `SNOUT_WORKERS=N` | 扫描线程数（默认：每核一个，4 到 16 之间） |
| `SNOUT_BULKBUF=N` | 每次读取目录的缓冲区字节数（默认 64 KiB） |

## 项目结构

```
src/
  main.rs       命令行：窗口、终端里的报告、性能测量、帮助
  scan.rs       扫描器：线程池、乱序到达的批次、目录树
  bulk/         自带补丁的 getattrlistbulk 绑定（见 THIRD_PARTY_NOTICES.md）
  treemap.rs    squarified 树图
  platform.rs   系统知道的事：强调色、外观、SF Symbols、窗口的工具栏条
  fonts.rs      系统字体：按界面用到的字重绘制，数字统一成一个宽度
  app/
    mod.rs      App：状态、帧循环、窗口的每一个动作
    canvas.rs   地图：绘制、悬停、缩放动画
    layout.rs   一帧的格子，小项合并
    toolbar.rs  工具栏、路径、搜索、显示选项
    sidebar.rs  扫描控件、位置、最大的文件、类型图例
    dialogs.rs  右键菜单、确认框、内容列表
    selftest.rs 为 --selftest 驱动界面（真实输入，离屏）
    showcase.rs 在窗口里演一项功能，给 README 出图（--showcase）
    bench.rs    量一帧的代价（--bench）
  demo.rs       演示盘：在内存里现编的一整台 Mac 的文件和目录（--demo）
  kind.rs       文件类型表
  theme.rs      颜色、主题、字体、文字样式
  gfx.rs        图标、按钮、文字适配
  a11y.rs       macOS 为 VoiceOver 拿到的界面：自己画的每一个控件的角色和名字
  menu.rs       菜单栏：各菜单有什么，菜单项的状态
  icon.rs       应用标记，软件渲染
  fmtutil.rs    字节大小和计数，窗口和终端打印的是同一种写法
  util.rs       诊断开关，以及扫描器从环境变量读的两个调节项
scripts/
  demo_tree.py       用真实文件搭一棵测试树，给测试和性能测量用
  selftest.py        跑图形界面自测并保存截图
  ci-selftest.sh     离屏自测，CI 和发版跑的就是它
  make-app.sh        构建并打包成 snout.app
  make-zip.sh        做成发布压缩包，并核对解压出来的东西
  make-pictures.py   README 的动图和截图，在演示盘上制作
  make-social-preview.py   GitHub 在指向本仓库的链接旁边显示的那张图
  release-gate.sh    标签、Cargo.toml 和更新日志必须是同一个版本
  release-notes.py   从更新日志生成发布说明
  accuracy.sh        扫描的字节总数等于 du -l 的，两种扫描器都查
assets/
  social-preview.png  那张图，在演示盘上制作
docs/
  .vitepress/        文档站 docs/：菜单、外观
  zh-CN/             同样的页面，中文
  gif/ screenshots/  动图和截图，全部在演示盘上制作
```

各部分做什么、一次扫描怎么变成一张地图：见[架构](https://sanbuphy.github.io/snout/zh-CN/contributing/architecture)。

## 参与贡献

欢迎报 bug、提 pull request——先读 [CONTRIBUTING.md](CONTRIBUTING.md) 和
[贡献指南](https://sanbuphy.github.io/snout/zh-CN/contributing/)。附截图时，确认里面没有你自己的路径。请遵守
[行为准则](CODE_OF_CONDUCT.md)。

安全问题不要发 issue：见 [SECURITY.md](SECURITY.md)。去哪里求助见 [SUPPORT.md](SUPPORT.md)，
项目怎么治理见 [GOVERNANCE.md](GOVERNANCE.md)。

## 许可

[MIT](LICENSE)。第三方组件及其许可见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
两份文件也随 `snout.app` 一起走，在 `Contents/Resources/Licences` 里。

思路来自 [SpaceSniffer](https://www.uderzo.it/main_products/space_sniffer/) 和
[WinDirStat](https://windirstat.net/)，snout 与它们不共享任何代码。
基于 [egui](https://github.com/emilk/egui)、[wgpu](https://github.com/gfx-rs/wgpu)、
[objc2](https://github.com/madsmtm/objc2)、
[getattrlistbulk](https://github.com/quivent/getattrlistbulk-rs) 构建；
读不到系统字体时才用 [Inter](https://rsms.me/inter/) 字体。
