---
description: 谁维护 snout、决定是怎么做的、支持什么、去哪里求助，以及接下来想要什么。
---

# 治理

## 维护者

snout 有一位维护者，[sanbuphy](https://github.com/sanbuphy)：审阅每个 pull request、
合并它、发布每个版本。[`CODEOWNERS`](https://github.com/sanbuphy/snout/blob/main/.github/CODEOWNERS)
为仓库里的每个文件写明了这个人，所以任何 pull request 上 GitHub 都会向这个人请求审阅。

## 决定是怎么做的

| 改动 | 怎么做 |
|---|---|
| 修复、文件类型表里的一个扩展名、一页文档、一个测试 | 直接提 pull request |
| 用户会看得见的任何新东西——一个视图、一种删除办法、一项权限、一个平台 | 先开 issue。表单问的是你想做成什么、什么帮得上忙；做法在那里商定之前不写代码 |
| 动手方向上的问题 | [Discussions](https://github.com/sanbuphy/snout/discussions)，答案留在那里给下一个来找的人 |
| 发布 | 由维护者来做，从 `main`，打一个标签。见[发布一个版本](./releases) |

[项目的规矩](./setup#项目的规矩)不由 pull request 改：隐私就是产品本身；不丢任何东西；
大小和 `du -l` 一致；一帧不超出预算；先问 macOS。破坏其中一条的 pull request 会被关掉，
并说明原因。

改变了项目做什么的决定，写在它被做出的地方——那个 issue 里——而用户看得出差别时，
也写进更新日志。

## 支持

| 为了 | 去哪里 | 可以期待什么 |
|---|---|---|
| 一个 bug | [开 issue，用 bug 表单](https://github.com/sanbuphy/snout/issues/new?template=bug_report.yml) | 修复进入最新的版本。在更早的版本里，答案是去更新 |
| 一个安全问题 | [私密报告表单](https://github.com/sanbuphy/snout/security/advisories/new)——绝不发公开的 issue | 几天之内有答复。见[政策](https://github.com/sanbuphy/snout/security/policy) |
| 使用上的问题 | [Discussions](https://github.com/sanbuphy/snout/discussions) | 有时间就答；反复被问到的，会成为[文档](../reference/troubleshooting)里的一页 |
| 一个想法 | [开 issue，用功能表单](https://github.com/sanbuphy/snout/issues/new?template=feature_request.yml) | 在写任何代码之前，先得到一句合不合适的话 |

这是一个人的项目。issue 按坏掉的人多少来排序处理；能在演示盘上复现的报告处理得最快：
见[诊断](../reference/diagnostics)。

## 版本

得到支持的是最新的版本。没有长期维护的版本，也没有为旧版本单独保留的分支：装一个版本
只要一分钟，也没有什么要带过去，所以旧版本里的问题，答案都是去更新。
见[版本与更新](../reference/releases)。

## 想要什么

没有时间表。不过有先后——这个项目接下来最想要的：

1. **来自 Intel Mac，以及 macOS 12 到 14 的反馈。** 两个构建都有自动化在 macOS 15
   上的检查；真实的 Intel Mac，以及 macOS 12 到 14，项目都还没有试过。
   见[兼容性](../reference/compatibility)
2. **移植到 Windows 或 Linux。** 准备好的地方比看上去多：见[Windows 与 Linux](./windows-and-linux)。
3. **VoiceOver**：还剩下的都在它的 issue 里，[#5](https://github.com/sanbuphy/snout/issues/5)。
4. **README 和这套页面的翻译。** 界面本身目前只有英文。
5. **文件类型表和演示盘**——小事，随时欢迎。

别的也欢迎，先开 issue。按规矩不在任何单子上的：任何会自己写文件、连上网络、
或者永久删除的东西。
