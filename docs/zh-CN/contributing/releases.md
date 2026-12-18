---
description: snout 的一个版本是怎么发的：标签、更新日志，还有构建并检查它的那个工作流。
---

# 发布新版本

给维护者。

发布就是一个标签；剩下的由
[Release 工作流](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
在 GitHub 的机器上完成——被发布的东西没有一样是在维护者的 Mac 上构建的。

1. 在 `Cargo.toml` 里设好版本，并让 `Cargo.lock` 跟着变
   （`cargo update -p snout`）。
2. 在 `CHANGELOG.md` 里写这个版本的那一节：工作流会把它复制进发布说明，
   而[文档站的更新日志](/zh-CN/changelog)读的是同一个文件。
3. 跑 `./scripts/release-gate.sh v0.2.3`。除非标签、`Cargo.toml`
   和更新日志说的是同一个版本，否则它会失败。
4. 推送，等 CI 通过，然后 `git tag v0.2.3 && git push origin v0.2.3`。

## 工作流做了什么

在一个标签上，它会：

- 在 Apple Silicon 运行器上构建 Apple Silicon 版，在 Intel 运行器上构建 Intel 版；
- 在每一个上跑格式检查、lint 和单元测试，然后对即将发布的那个可执行文件跑自测；
- 用两种扫描器量这个构建的字节总数，和 `du -l` 比——在一棵演示树和运行器的
  `/Applications` 上——不完全一致就什么都不发布；
- 把每个构建包成 `snout.app`，折叠成 `snout-macos-arm64.zip` 或
  `snout-macos-x86_64.zip`，并检查 `unzip` 解出来的是什么；
- 把许可放进应用——snout 自己的、第三方声明以及它们指向的文本，在
  `Contents/Resources/Licences` 里——声明指向了应用没带上的文件，构建就失败；
- 发布两个归档，附上 `SHA256SUMS`、一份签了名的说明（记下是哪次提交、哪次运行
  生成了它们），以及这个版本的发布说明。

想排练而不发布，在 Actions 页选 **Run workflow**：文件会作为那次运行的产物留下。

## 发布之后

- [文档站](https://sanbuphy.github.io/snout/) 会自己从 `main` 构建；
  它的更新日志就是仓库的那一份。
- 如果这个版本让界面上的某张图变了样，图在打标签之前就已经重做过了——
  见[演示盘与文档里的图片](./pictures)。
