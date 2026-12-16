# 演示盘与文档里的图片

这个仓库里有两样东西都被叫作「演示盘」，各有各的用处。这些页面用名字把它们分开：
**演示盘**是内存里现编的那块，**测试树**是真实文件搭的那棵。

## 内存里的演示盘

`snout --demo` 打开一块由 snout 在内存里现编的盘：368,033 个文件、67,688
个目录——Xcode、各种缓存、照片图库、虚拟机、几个中文和日文目录名——每次都一样。
它的读法和读硬盘上的目录树一模一样，一个目录一个目录地来，所以界面的表现
和在真实磁盘上完全相同；但什么都不读，在它上面做的任何操作——包括
「移到废纸篓」——都不会碰一个文件。

它是 `src/demo.rs`，带测试。它是用来试 snout 的，用来复现一个问题而里面没有你的
路径的，也是用来出每一张图的。

缺一种文件类型、缺一个目录，都欢迎补上——在同一个文件里带上测试。

## 测试树

```sh
python3 scripts/demo_tree.py DemoDisk --scale 0.1
```

搭出测试树：用 APFS 克隆搭的一棵真实文件的树，几乎不占磁盘空间。自测和性能测量需要一块
读得到的盘，这就是那块盘。[测试与检查](./testing) 说了它用在哪里。

## README 和这些页面里的图片

每一张动图、每一张截图都是真实界面的录像，而且全都在内存里的演示盘上做——
所以你或任何人的文件都不可能出现在图里。

`snout --showcase SCENE --demo` 让应用在自己的窗口里把一项功能演一遍——
它移动一个自己画的指针，点击、打字——然后：

```sh
python3 scripts/make-pictures.py              # 每一张动图，每一张截图
python3 scripts/make-pictures.py gif zoom     # 其中一张
python3 scripts/make-pictures.py stills dark-menu
```

把场景演一遍，只录那个窗口——屏幕上别的一概不录——写进 `docs/gif/` 和
`docs/screenshots/`。它需要 Pillow、一份 release 构建，以及屏幕录制权限。
改动让界面看起来不一样了，就跑一遍，提交之前把每一张图都看一遍。

**绝不在真实目录上做图。** 图里有的就是窗口里有的：在一个真实的目录上做图，
等于把你的路径放进仓库。

脚本拒绝这么做：「废纸篓」那个场景它只在演示盘上、或一棵用完就扔的树上——在临时目录或
`/tmp` 下的——演，而且文件里除了图片本身，它什么都不留。

## 社交预览图

`assets/social-preview.png` 是 GitHub 在指向本仓库的链接旁边显示的那张图——聊天里的
卡片、搜索结果里都是它。它由应用的图标、名字和一张演示盘的截图组成：

```sh
python3 scripts/make-social-preview.py
```

从 `docs/screenshots/dark-overview.png` 生成；那张截图变了就重新做一张。GitHub 那边
要手动上传，在 Settings → General → Social preview：它的 API 没有这道门。

## 一个新场景，或一张新截图

两者都定义在 `src/app/showcase.rs`：场景在 `SCENES` 里，截图在 `stills()` 里。
先在那里加一个，再把它的名字加进 `scripts/make-pictures.py` 的 `SCENES`——
然后把图做出来。
