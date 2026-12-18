---
description: 怎么帮上 snout：报 bug、提想法、挑一件上手的事——还有每个改动都要守的规矩。
---

# 参与贡献的方式

谢谢你来帮忙。snout 是个小项目，规矩却很硬——隐私、绝不弄丢数据、大小和 `du` 一致、
每一帧不超预算——每一面都欢迎出力。

## 先做其中一件

- **发现了 bug**：用
  [bug 报告模板](https://github.com/sanbuphy/snout/issues/new?template=bug_report.yml)
  开一个 issue。说你做了什么、期望什么、实际发生了什么；`snout --version`、
  macOS 版本和芯片（Apple Silicon 还是 Intel）都有帮助。`SNOUT_DEBUG=1`
  会给出诊断输出——里面有你的路径，发之前先看一遍。能的话在演示盘上复现
  （`snout --demo`）。
- **有想法**：用
  [功能建议模板](https://github.com/sanbuphy/snout/issues/new?template=feature_request.yml)
  开一个 issue。大的改动——一个新的视图、移植、新的扫描器——先开 issue，
  写代码之前先把方案谈定。
- **安全问题**不公开提：
  [私下报告](https://github.com/sanbuphy/snout/security/advisories/new)。
- **用起来有疑问**：[Discussions](https://github.com/sanbuphy/snout/discussions)，
  答案会留给下一个来找的人。

## 然后挑你喜欢的

| 如果你喜欢…… | 可以从这里开始 |
|---|---|
| 用这个应用，并且说出哪里不对 | 带复现步骤的 bug 报告 |
| 小而完整的事情 | 下面的[容易上手的问题](#容易上手的问题) |
| 写字 | 这些页面：缺的一步、读不顺的一句话、一种翻译 |
| 画界面 | 显示选项、列表窗口——心里记着「界面要安静」这条规矩 |
| 让东西变快 | [让 snout 更快](./performance) |
| 做系统层的事 | [Windows 与 Linux](./windows-and-linux)——移植是最想要的贡献 |
| 把东西做得更像真的 | [演示盘](./pictures)：让它更像一台真的 Mac，带上测试 |
| 让它对每个人都好用 | [无障碍](../reference/accessibility)：键盘、旁白 |

## 容易上手的问题

- `src/kind.rs` 里的**文件类型表**：加上你在现实里遇到的扩展名，带一个测试。
- `src/demo.rs` 里的**演示盘**：让它更像一台真的 Mac。
- **翻译**——README 的，和这些页面的。
- README 或这里**一张可以更清楚的图**，只能在演示盘上做。

更大的想法（列表窗口里的 Quick Look、Linux 引擎）也欢迎——先开 issue，
好把方案谈定。

## 每一个改动都要守的

[项目的规矩](./setup#项目的规矩)，一句话一条：隐私就是产品本身；绝不弄丢数据；
路径是个人数据；大小必须和 `du -l` 一致；一帧是一份预算；先问 macOS。

还有[行为准则](https://github.com/sanbuphy/snout/blob/main/CODE_OF_CONDUCT.md)：
友善而具体，假定对方是出于好意。

## 接下来

- [开发环境](./setup)——跑起来、项目结构、规矩
- [架构](./architecture)——各部分做什么，一次扫描怎么变成一张地图
- [约定](./conventions)——一份改动是怎么写的
- [治理](./governance)——谁来决定、支持什么、接下来想要什么
- [测试与检查](./testing)——CI 跑什么，怎么加一条检查
- [让 snout 更快](./performance)
- [Windows 与 Linux](./windows-and-linux)
- [演示盘与文档里的图片](./pictures)
- [发布新版本](./releases)——给维护者
- [完善这份文档](./docs)
