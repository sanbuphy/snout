---
description: 下载 snout、第一次打开它、做第一次扫描——或者从源码编译。
---

# 快速上手

snout 把磁盘画成一张地图：每个文件是一个矩形，面积等于它**实际占用的磁盘空间**。
谁大谁显眼。点一下就能钻进去，通常两次点击就能找到罪魁祸首。

## 需要什么

- 一台 **macOS 12 或更高版本**的 Mac。Apple Silicon 和 Intel 各有一个构建。
- 已在 Apple Silicon 的 macOS 26 与 27 上测试。Intel 版由发布工作流在 Intel 的 macOS
  运行器上构建并测试，但还没有在真实的 Intel Mac 上确认过——欢迎反馈。
  哪里验证过、由谁验证，见[兼容性](../reference/compatibility)。
- 别的都不需要：没有安装程序，没有账号，没有依赖。

## 下载

在 [最新版本](https://github.com/sanbuphy/snout/releases) 取 `snout-macos-arm64.zip`
（Apple Silicon）或 `snout-macos-x86_64.zip`（Intel），解压后把 `snout.app` 放进「应用程序」。

每个版本都由仓库自己的
[Release 工作流](https://github.com/sanbuphy/snout/actions/workflows/release.yml)
从标签构建，在 GitHub 的机器上完成，并附有 `SHA256SUMS` 和一份签名说明，
记下是哪次提交生成了这些文件。下载后可以核对——在压缩包解压出来的那个目录里：

```sh
shasum -a 256 -c SHA256SUMS
```

### 第一次打开

应用没有经过公证，macOS 第一次会拦：在应用上点右键选「打开」一次即可，
之后就和别的应用一样了。也可以在终端里：

```sh
xattr -cr /Applications/snout.app
```

## 更新

取新版本的压缩包，把里面的 `snout.app` 放进「应用程序」，替换掉旧的那个。别的都不用做：
snout 没有设置，也不保留自己的文件，所以从一个版本到下一个版本，没有什么要带过去。
它自己不检查更新——它不建立网络连接——所以请在仓库页上留意版本发布。
连命令一起，见[版本与更新](../reference/releases)。

## 自己编译

需要 Xcode 或命令行工具，以及 [Rust](https://rustup.rs)（1.95 或更高版本）：

```sh
git clone https://github.com/sanbuphy/snout
cd snout
cargo build --release
open target/release/snout            # 单个可执行文件，没有其它依赖
scripts/make-app.sh                  # 或者打包成 target/dist/snout.app
```

## 第一次扫描

欢迎界面有三个按钮：

- **Scan Home Folder**——磁盘上的东西多半在这里。
- **Scan Entire Disk**——整个磁盘，未用的空间也画在图里。
- **Choose Folder…**——任意文件夹。

也可以把文件夹拖到窗口的任意位置。

地图在读盘的过程中逐渐铺开，没有进度条要等。有一件事要知道：macOS 把一些目录留给了
自己——`~/Library/Mail`、Time Machine 备份、别的用户的主目录——只有拿到
**完全磁盘访问权限**才读得到。没有它时，snout 会数出有多少目录读不到并告诉你。
[扫描](./scanning) 说了怎么读到它们。

## 还不想指向自己的磁盘？

打开一块在内存里现编的盘：

```sh
./target/release/snout --demo
```

里面每个名字都是编的，也不从硬盘读任何东西。[演示盘](./demo-disk) 说明了它是做什么用的。

## 接下来

- [窗口一览](./window)——什么在哪里
- [读懂地图](./map)——怎么看出空间被谁占了
- [安全地腾出空间](./clean-up)
- [键盘与鼠标](../reference/shortcuts)——所有快捷键在一页上
- [命令行](../reference/cli)——同一个应用，在终端里
- [出问题时](../reference/troubleshooting)——以及怎么弄清是哪里出了问题
