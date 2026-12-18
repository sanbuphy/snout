---
description: 把 snout 移植到 Windows 或 Linux 需要什么：哪些已经是可移植的，哪些还挡在路上。
---

# Windows 与 Linux

snout 现在是一个 macOS 应用：在别的系统上还编译不了。**移植是这个项目最想要的
贡献**——而已经为它铺好的路，比上一句话听上去要多。这一页说哪些已经是可移植的，
哪些还挡在路上，以及一次移植可以怎么走。

## 移植出来的是什么

在另一个系统上的同一个应用：磁盘的树图，由 GPU 绘制（wgpu 支持 Vulkan、
Direct3D 12 和 Metal）；同样的隐私规矩——不写任何东西，不发送任何东西；
同样的安全规矩——废纸篓，并且先问一句；大小和那个系统自己的 `du` 一致。

## 已经可移植的部分

写的时候就是奔着这个去的，现在也能直接编译：

- **树图、布局、搜索、演示盘、扫描器的目录树和批处理**——纯 Rust。128 个单元测试
  里除了十个，在哪儿都能跑。
- **扫描器的另一个引擎。** `SNOUT_WALKER=jwalk` 用 `jwalk` 这个 crate 读目录树，
  在任何系统上都能跑，速度大约是三分之一。在不是 macOS 的系统上它是唯一的引擎：
  `src/scan.rs` 的 `spawn()` 在那里会选它。
- **打开文件，以及在文件管理器里显示。** `src/app/mod.rs` 里的 `open_command`
  和 `reveal_path` 为三个系统各写了一支：`open`、`xdg-open`、`cmd /C start`；
  以及 `open -R`、对上级目录 `xdg-open`、`explorer /select,`。在 macOS 之外，
  菜单里写的甚至是 *Show in file manager*。
- **主修饰键。** 每个快捷键只写一遍：macOS 上是 ⌘，别处是 Ctrl
  （`src/app/mod.rs`）。工具栏的提示也跟着变。
- **废纸篓**走的是 `trash` 这个 crate，三个系统它都认识。
- **卷的容量**来自 `fs2`，选文件夹的对话框来自 `rfd`；两个都是跨平台的。
- **字体。** Inter 字库已经在可执行文件里了——本是为了一台交不出系统字体的 Mac
  准备的，放到别的系统上也够用——中文、日文、韩文和谚文的备用字体表里，
  有 Linux 上的文件（`/usr/share/fonts/…`，Noto、Nanum），也有 Windows 上的
  （`msyh.ttc`、`simhei.ttf`、`malgun.ttf`）。
- **窗口图标**在 macOS 之外会自己画出来（`src/icon.rs`）。

## 挡在路上的

按每一件的工作量排：

1. **`src/platform.rs` 和 objc2 那几个 crate**——窗口从 macOS 拿到的东西。
   强调色、SF Symbols（`src/gfx.rs` 里 `Icon` 的二十五个图标）、统一的标题条、
   还有那个「关掉就结束程序」的关闭，全都是 AppKit，而这个模块只在 macOS 上编译。
   在别的系统上，现在每个图标都是一个实心的点。移植需要一套图标、一两个颜色
   （有系统强调色就用，没有就用一个好用的默认值——七套主题里有四套自带强调色），
   以及一条不假定 macOS
   红黄绿三个按钮的标题栏（`theme::metrics`）。
2. **废纸篓的调用。** `src/app/mod.rs` 里的 `move_to_trash` 设了 macOS 的删除方式
   （`trash::macos::DeleteMethod::NsFileManager`）——这个 crate 是跨平台的，
   这次调用却没有放在 `cfg` 后面。这个函数要按系统各选各的。
3. **自测里的那个来回。** 它把一个文件移进废纸篓，再按文件的身份放回去
   （`src/app/selftest.rs` 里的 `FileId`、`take_back`）——用的是 `~/.Trash`、
   `MetadataExt` 和 `localtime_r`，Windows 上一个都没有。每个系统需要自己的一套
   「在废纸篓里找到它、带回来」，否则证明废纸篓能用的那个测试在那里跑不起来。
4. **一个快的扫描器。** `getattrlistbulk` 是 macOS 的。Linux 想要带 `statx` 的
   `getdents64`；Windows 想要 NTFS 的主文件表，或者 `FindFirstFileExW`。
   每一个都是单独的一个课题——也是让这个应用**快**起来、而不只是「能跑」的东西。
   在 Unix 之外，`disk_size` 会退回到逻辑大小，那不是磁盘被占满的那个数。
5. **零散的 unix 假定。** `src/scan.rs` 里的 `use std::os::unix::ffi::OsStrExt`
   （路径哈希），现在是无条件的；`is_volume_root` 只认识 `/` 和 `/Volumes/X`，
   不认识盘符；侧栏里的 `/Applications` 和 `/`；一段写着 ⌘ 的用法说明；
   还有侧栏自己的快捷键——Mac 上是 ⌃⌘S，别的系统有别的写法。
6. **打包、脚本和 CI。** `scripts/make-app.sh` 和 `make-zip.sh` 做的是 `.app`
   （`iconutil`、`codesign`、`lipo`、`ditto`）；`scripts/accuracy.sh` 是和 `du -l`
   比；`scripts/demo_tree.py` 用 APFS 的 `clonefile` 克隆文件；构建和测试的工作流只在 macOS
   运行器上跑（读锁文件的那个在 `ubuntu-latest` 上）。移植要带来自己的一套：一个归档或安装包、一次和那个系统的工具
   对比的准确性检查、一个在那里能用的建树脚本，以及 `ubuntu-latest` 和
   `windows-latest` 上的 CI。

## 一次移植可以怎么走

按这个顺序，每一步都是一个能编译、能运行的 pull request：

1. **先让它在别处编译通过**——给第 2、3、5 项加上 `cfg`，用 jwalk 引擎和
   自带的 Inter。它会又慢又朴素，但它能跑。
2. **给第 1 项做一个平台层**：每个系统一个小模块，给窗口它的图标、强调色和标题条。
3. **另外两个系统上的 CI**——先是单元测试，然后是不带废纸篓来回的自测，再是带的。
4. **打包，以及每个系统的准确性检查。**
5. **快的扫描器。** 放在最后：工作量最大，要称得上「移植完成」却最不需要它。

## 写第一行之前

开一个 issue，说明你想认领哪一步、在哪个系统上。这是实际的做法：这几步碰的是
同样那几个文件，`platform.rs` 里两个人同时动手，就已经超了。

## 没有承诺的

日期。会被测到的，是那些手边就有那个系统的贡献者带来的东西——并且他们会一直用下去。
