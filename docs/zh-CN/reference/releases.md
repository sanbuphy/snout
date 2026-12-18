---
description: snout 的版本发布在哪里、每个版本里有什么、怎么确认下载到的是项目自己的文件、怎么更新，以及版本号是怎么编的。
---

# 版本与更新

## 在哪里

在仓库里：[github.com/sanbuphy/snout/releases](https://github.com/sanbuphy/snout/releases)。
最新的版本永远在同一个地址：`releases/latest`。一个版本到下一个版本改了什么，
见[更新日志](../changelog)。

## 一个版本里有什么

| 文件 | 是什么 |
|---|---|
| `snout-macos-arm64.zip` | `snout.app`，给 Apple Silicon |
| `snout-macos-x86_64.zip` | `snout.app`，给 Intel |
| `SHA256SUMS` | 两个压缩包的 SHA-256 |

应用里只有一个可执行文件，约 13 MB。压缩包的名字里没有版本号：每个版本有自己的页面，
页面上的文件就是那个版本的。

## 一个版本是怎么做出来的

一个版本就是一个标签。
[Release 工作流](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
在 GitHub 的机器上从这个标签构建两个压缩包；在每一种 Mac 上，代码格式检查通过、clippy
没有意见、单元测试通过、界面自测在深浅两种外观下通过、各项总数和 `du -l` 逐字节一致之前，
它什么也不发布。版本页面上的说明，是更新日志里这个版本的那一节。
整个过程见[发布一个版本](../contributing/releases)。

## 核对下载

每个版本带着两样凭据，说明文件是项目自己的。

**校验和**说明压缩包就是发布出去的那一个。在放着压缩包和 `SHA256SUMS` 的目录里：

```sh
shasum -a 256 -c SHA256SUMS --ignore-missing
```

`--ignore-missing` 是给只下载了两个压缩包之一的情况用的。答案每个压缩包一行，
以 `OK` 结尾。

**证明文件（attestation）**说明是谁构建的。GitHub 对「哪个工作流、在哪个仓库、
从哪次提交」生成了每个文件签一份说明，并且保存着：

```sh
gh attestation verify snout-macos-arm64.zip -R sanbuphy/snout
```

需要装好并登录 [GitHub CLI](https://cli.github.com)。答案里是仓库的 Release 工作流，
以及这个标签所指的提交。

这两样都不管的一件事：应用**没有经过公证**，也没有 Developer ID 签名。取而代之，
每个构建带着一个临时签名（ad-hoc），它能说明应用在构建之后没有被改动过，
但说明不了是谁构建的——「谁」正是证明文件的用处。这样的应用 macOS 第一次会拦：
见[第一次打开](../guide/getting-started#第一次打开)。

## 更新

snout 不检查更新。它不建立网络连接，这是一条不会为任何事破例的规则：见[安全](./security)。

1. 从[最新版本](https://github.com/sanbuphy/snout/releases/latest) 取压缩包。
2. 退出 snout。
3. 把压缩包里的 `snout.app` 放进「应用程序」，替换掉旧的那个。

别的什么都不用做。不管旧的是哪个版本，snout 没有设置、历史或自己的文件要带过去——
从任何版本更新，都是同样这三步。删掉它也是这三步，只是换成了放进废纸篓。

## 这台 Mac 上是哪个版本

**snout → About snout**，或者在终端里：

```sh
/Applications/snout.app/Contents/MacOS/snout --version
```

它打印一行：`snout`，一个空格，然后是版本号。

## 版本号是怎么编的

`major.minor.patch`，依照[语义化版本](https://semver.org/lang/zh-CN/)；更新日志依照
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/)。

没有时间表。有值得发的东西——一个修复，或者一个做完了的功能——就发一个版本，
每一个都接替上一个：得到修复的是最新的版本，对更早的版本，任何问题的答案都是去更新。
想收到版本通知，在仓库页上：**Watch → Custom → Releases**。
