---
description: 改动 snout 时遵循的约定——Rust、测试、提交、pull request、依赖、文档——以及不被接受的东西。
---

# 约定

项目的规矩——隐私、不丢数据、大小和 `du` 一致——在[开发环境](./setup#项目的规矩)里。
这一页说的是一份改动是怎么写的。

## Rust

- Edition 2021。能构建 snout 的最老的 Rust 是 1.95，即 `Cargo.toml` 的 `rust-version`；
  每次改动 CI 都恰好用它构建一遍，所以需要更新版本的依赖会在那里失败。
- `cargo fmt --all`，用 rustfmt 的默认值。没有配置文件，也没有任何代码被排除在格式化之外。
- `cargo clippy --all-targets -- -D warnings`：警告就是错误，CI 里如此，Mac 上也一样。
  API 参考文档也照此办理——`cargo doc --no-deps --document-private-items` 加 `-D warnings`——
  所以注释里一个指向不存在之处的链接会让改动失败。
- `unsafe` 只出现在和 macOS 说话的地方：`platform.rs`、`menu.rs`，还有 `bulk/` 里自带的
  绑定。除此之外没有，只除了自测里的一行。
- 从磁盘上来的东西，没有一样被 `unwrap` 或 `expect`。读不了的目录算作读不到，扫描继续：
  一块能让 snout 崩溃的磁盘是安全问题，不只是一次崩溃。
- 要紧的数字是有名字的常量，带着说明用途的注释，在[上限](../reference/limits) 里有一行。
- 注释说的是为什么，用平实的句子，和现有的那些一样。
- `mimalloc` 是全局分配器；扫描器和文件类型表里的映射用 `rustc-hash` 的。

## 测试

- 单元测试写在它所守护的代码旁边，在同一个文件里，放在 `#[cfg(test)]` 之下。
  `cargo test --release` 全部运行。
- 测试以它守护的那条规矩命名：`a_stop_lives_only_while_a_scan_runs`。
- 一份改动带着那个没有这份改动就会失败的测试。修的是 bug 时，那是自测里本可以抓住它的
  一个检查。
- 自测驱动的是真实的界面：`python3 scripts/selftest.py`。窗口里加了一个控件，就要把它加进
  自测读的那棵树，带上角色和名字。
- 改了界面或扫描器，就写明 `snout --bench` 在改动前后各量到了什么。

这几样各自怎么运行，见[测试与检查](./testing)。

## 提交

- 第一行说这份改动做了什么，是一个平实的句子，没有前缀，没有句号：*A stopped scan has a
  Rescan, and the status bar says what a scan is waiting for.* `git log` 里是它的样子。
- 正文说这份改动为什么做——还试过什么、又放下了什么。
- 一个提交只做一件事。

## Pull request

- 小到能一口气读完。更大的改动分几步来，每一步都让 `main` 是能用的。
- [模板](https://github.com/sanbuphy/snout/blob/main/.github/pull_request_template.md)
  里是那张单子：格式、clippy 和测试；自测，修 bug 时带上新加的检查；动了扫描器或树时，
  和 `du -l` 对过的字节总数；动了界面或扫描器时，`--bench` 的结果；还有 diff 和截图里
  没有任何属于你个人的东西。
- CI 在每个 pull request 上运行，在每次推送到 `main` 时也运行：格式、clippy、API 参考、
  用最老的 Rust 构建一遍、单元测试、对打包好的应用在深浅两种外观下跑自测、做压缩包——
  还有对锁文件跑 `cargo deny`。全部通过，改动才会被合并。
- 不带任何属于你的东西：路径、用户名、电脑名、文件名——提交信息里不写，测试的名字里不写，
  贴进 pull request 的输出里没有，图片里没有。图片永远在演示盘上做。
- 每个 pull request 合并前都经过维护者的审阅。

## 依赖

详细的说法在[依赖](./setup#依赖)下面。

- 要少，每一个都为了系统给不了的东西。新加一个是一个决定，不是图方便：带来它的那个
  pull request 要说明它替代了系统里的什么。
- 只要宽松的许可——`deny.toml` 里的那张表——没有任何 copyleft。
- 只从 crates.io 取；不依赖 Git 仓库；不用通配版本。`cargo deny check` 会让破坏其中任何
  一条的改动失败，也会让带来未关闭的安全通告的改动失败；已撤回的版本是一条警告。
  没有例外。
- Dependabot 每周开一个 pull request 带来最新的东西；egui 的次版本和大版本的升级由手工完成。
- 工作流用的是 GitHub 自家按大版本号引用的 action。其中唯一的第三方 action 固定到一个
  提交，`cargo-deny` 固定到它发布时公布的 SHA-256。

## 文档

- 用户看得见的改动写进 `CHANGELOG.md` 的 *Unreleased* 之下，用那里已有的语气。
- 某样东西怎么工作的变了，就改写它怎么工作的那一页——英文和中文都改。
- 页面只写现状，从不写计划。
- 改动在窗口里看得出来时，图片重做：见[演示盘与文档里的图片](./pictures)。

其余见[改进这些文档](./docs)。

## 不被接受的

- 没有事先商定的日志、历史、设置文件、缓存或网络连接。某个功能好像需要其中之一，
  就先提出来说，并且默认关闭。
- 永久删除的办法，或者不经确认就删除的办法。
- 带 copyleft 许可的依赖。
- 在真实的磁盘上做的图片——或者任何带着某个人路径的东西。
