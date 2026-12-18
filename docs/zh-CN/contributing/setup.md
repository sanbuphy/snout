---
description: 改 snout 要装什么、怎么跑起来、仓库是怎么排的，以及项目的规矩。
---

# 开发环境

## 需要什么

macOS，带 Xcode 或命令行工具；稳定的 Rust 工具链，1.95 或更高版本（[rustup](https://rustup.rs)）。
脚本要 Python 3。出图要 Pillow。文档站要 Node——仓库里只有它要 Node。

snout 是一个 macOS 应用：在别的系统上还编译不了。
[Windows 与 Linux](./windows-and-linux) 说了为什么，以及移植需要什么。

## 跑起来

```sh
git clone https://github.com/sanbuphy/snout
cd snout
cargo run --release --                      # 应用
cargo run --release -- ~/Downloads          # ……已经在扫描一个目录
cargo run --release -- --demo               # ……在演示盘上，内存里现编的那块
```

第一次编译要几分钟，之后只要几秒。

## 项目结构

```text
src/
  main.rs       命令行：窗口、终端里的报告、性能测量、帮助
  scan.rs       扫描器：线程池、乱序到达的批次、目录树
  bulk/         vendored 的 getattrlistbulk 绑定（见 THIRD_PARTY_NOTICES.md）
  treemap.rs    squarified 树图
  platform.rs   系统知道的东西：强调色、外观、SF Symbols、窗口的工具栏条
  fonts.rs      系统字体：按界面用到的字重绘制，数字统一成一个宽度
  app/
    mod.rs      App：状态、帧循环、窗口的每一个动作
    canvas.rs   地图：绘制、悬停、缩放动画
    layout.rs   一帧的格子，过小项的合并
    toolbar.rs  工具栏、路径、搜索、显示选项
    sidebar.rs  扫描控件、位置、最大的文件、类型图例
    dialogs.rs  右键菜单、确认对话框、内容列表
    selftest.rs 为 --selftest 驱动界面（真实输入，离屏）
    showcase.rs 在窗口里演一项功能，给 README 出图（--showcase）
    bench.rs    量一帧的代价（--bench）
  demo.rs       演示盘：一台 Mac 该有的文件和目录，内存里现编（--demo）
  kind.rs       文件类型表
  theme.rs      颜色、主题、字体、文字样式
  gfx.rs        图标、按钮、文字排版
  a11y.rs       macOS 为 VoiceOver 拿到的界面：自己画的每一个控件的角色和名字
  menu.rs       菜单栏：各菜单有什么，菜单项的状态
  icon.rs       应用标记，软件渲染
  fmtutil.rs    字节大小和计数，窗口和终端打印的是同一种写法
  util.rs       诊断开关，以及扫描器从环境变量读的两个调节项
scripts/
  demo_tree.py       用真实文件搭一棵演示盘目录树，给测试和性能测量用
  selftest.py        跑图形界面的自测，并留下截图
  ci-selftest.sh     离屏自测，CI 和发布跑的就是它
  make-app.sh        构建并打包成 snout.app
  make-zip.sh        折叠成发布归档，并检查解出来的是什么
  make-pictures.py   README 的动图和截图，在演示盘上
  make-social-preview.py   GitHub 在指向本仓库的链接旁边显示的那张图
  release-gate.sh    标签、Cargo.toml 和更新日志必须是同一个版本
  release-notes.py   从更新日志生成发布说明
  accuracy.sh        扫描的字节总数等于 du -l 的，两种扫描器都是
assets/
  social-preview.png  那张图，在演示盘上制作
docs/
  .vitepress/        文档站的配置和主题
  zh-CN/             同样的页面，中文
  gif/、screenshots/ 图片，全部在演示盘上制作
```

各部分做什么、一次扫描怎么变成一张地图：见[架构](./architecture)。

## 依赖

很少，每一个都是为了系统没有给的东西——各是为什么，`Cargo.toml` 里的注释说了。
[Dependabot](https://github.com/sanbuphy/snout/network/updates) 每周检查一次 crate、
工作流跑的 action、文档站的构建工具是不是最新，各开一个 pull request；CI 像测任何
改动一样测它。

界面用的 egui——经 `eframe` 引入，旁边带着字体提供者——是唯一的例外：它的每一个
小版本都会改 API，而界面就建在这些 API 的细节上，所以 `.github/dependabot.yml`
把这些升级留给人来做，上一次就是
[#2](https://github.com/sanbuphy/snout/issues/2)，从 0.29 到 0.38——再做下一次之前，
值得先读一读它的计划。所用版本之内的补丁仍然会来，是每周那一组之外单独的一个
pull request：它可能弄坏什么，就单独弄坏那一个。`read-fonts`——在系统字体里找宽度
的那个——以同样的方式跟着文字引擎读字体用的版本，锁文件里就只有它的一份。

文档站立在 VitePress 1.6 上，底下换成了 Vite 6，原因写在[这些页面](./docs)里。

`Cargo.toml` 写明了能编译它的最老的 Rust（`rust-version`：1.95）。CI 每次都用这个
版本原样编译一遍，哪个依赖需要更新的版本，就在那里连同带来它的更新一起失败——
`parlance` 0.1.2 就会这样，所以锁文件里留着它的 0.1.1。这个数字只手工改动，发布时
写进说明。

CI 每次改动都用 `cargo deny check` 读一遍锁文件（本地运行：`cargo install cargo-deny`）：
二进制链接到的每个 crate，许可证都在 `deny.toml` 的清单里——只收宽松的许可，不带任何
copyleft 条款——并且来自 crates.io；没有一个在 [RustSec](https://rustsec.org) 的数据库里
有未关闭的通告，也没有一个是作者已撤回的版本。没有例外：snout 用 `read-fonts` 读
字体，egui 0.38 的文字引擎也带着它自己的 crate，锁文件里曾经带着的那个无人维护的
解析器就这样没了（[#6](https://github.com/sanbuphy/snout/issues/6)）。

## 项目的规矩

- **隐私就是产品本身。** 没有日志、历史、设置文件、网络、遥测。连「匿名化的」
  也没有。如果一个功能似乎需要其中一样，它就得先问，并且默认关闭。
- **绝不弄丢数据。** 删除走废纸篓——系统自己的 API，从不靠操纵 Finder——
  并且先确认。打开文件也会先问。
- **路径是个人数据。** 线程名、测试里打印的窗口标题、pull request
  里的截图：查两遍，确认它们没有带上你的真实路径、用户名或文件名。
- **大小必须和 `du -l` 一致。** 如果一个改动改变了扫描的字节总数，
  那它要么是错的，要么是在修 bug——用一次和 `du -l` 的前后对比证明是哪一种。
  `scripts/accuracy.sh BINARY TREE…` 做的就是这个对比，发布工作流在每次
  构建、发布之前都会跑它。
- **一帧是一份预算。** 120 Hz 屏幕上，界面线程每帧大约有 8 ms，
  慢一些的 Mac 上更少。改动了界面或扫描器，就在前后各跑一次
  `snout --bench DemoDisk`：带 `--headless` 是在离屏量，可以同口径对比；
  不带它，它会开一个窗口，报告一帧在屏幕上真正花多少。
  如果扫描期间的平均帧时间的变化超出了两次运行之间的波动，推之前先弄清楚为什么。
- **先问 macOS。** 凡是系统有约定的地方——字重、控件的高度、一个符号、
  一个颜色——就用系统的（`theme.rs` 和 `platform.rs`）；只有 macOS
  没有对应物的地方，才自己画。
- **自己画的控件都有名字。** 窗口里没有一个是 macOS 的控件，所以每一个都要经
  `a11y.rs` 告诉 macOS——它的角色和名字（`a11y::named`、`a11y::described`）；
  只在指针下才画出来的东西，节点也一直在，因为读屏软件没法悬停。自测在离屏的
  每一帧读这棵树：树里有一个没有角色、没有名字的控件，这一趟就失败。
- 界面保持安静：更少的颜色、更少的控件、读得懂的标签。

## 提交 pull request

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --release
python3 scripts/selftest.py
```

四个都必须通过；CI 在每个 pull request 上都会跑。
[pull request 模板](https://github.com/sanbuphy/snout/blob/main/.github/pull_request_template.md)
是它的简表。修 bug 的改动，要在自测里加一条本来能抓到这个 bug 的检查；
动了界面或扫描器的改动，要附上 `snout --bench` 在改动前后的输出。
[测试与检查](./testing) 说了怎么做。

一条提交的第一行说明这个改动做了什么，用一个平常的句子——`git log` 里看得出样子。
一份改动怎么写，其余的部分——测试、提交、依赖、不被接受的东西——见[约定](./conventions)。
