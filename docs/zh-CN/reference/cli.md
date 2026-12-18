---
description: snout 命令的每个选项：窗口、终端里的报告、退出状态和环境变量。
---

# 命令行

这个应用就是一个可执行文件。不带参数运行，它打开窗口；下面的选项有的改的是这扇窗口，
`--headless` 则让它在终端里干活。`snout --help` 会打印全部说明。

```text
snout [PATH...]                 Launch the GUI (paths are scanned on startup)
snout --demo                    Launch the GUI on a demo disk, made up in memory
snout --headless [OPT] PATH...  Print a disk usage report, no GUI
```

## 选项

| 选项 | 作用 |
|---|---|
| `PATH…` | 启动时就扫描的文件夹 |
| `--theme THEME` | 外观：`dark`、`light` 或 `system`（默认） |
| `--style NAME` | 主题——地图和强调色的配色：`system`（默认）、`pastel`、`vivid`、`ocean`、`autumn`、`berry` 或 `graphite`。见[显示选项与外观](../guide/options) |
| `--demo` | 打开[演示盘](../guide/demo-disk)。不接受文件夹 |
| `--headless` | 打印一份磁盘占用报告，不开窗口 |
| `--depth N` | 报告的层数，1 到 8（默认 1） |
| `--no-progress` | 报告里不带进度行 |
| `--bench` | 量一帧的代价——见[有多快](./performance) |
| `--showcase NAME` | 在窗口里演一个场景，给 README 出图用——见[演示盘与文档里的图片](../contributing/pictures) |
| `--selftest` | 自己驱动界面并报告结果，给项目自己的检查用——见[测试与检查](../contributing/testing)。它会把给定目录里的两个文件移进废纸篓，再放回去 |
| `--help`、`--version` | 帮助；版本。简写是 `-h` 和 `-V` |

`--demo` 不能和 `--headless`、`--bench` 或 `--selftest` 一起用：它是一扇窗口，
里面是一块并不存在的盘。

还有三个是给项目自己的脚本用的，帮助里没有：

| 选项 | 作用 |
|---|---|
| `--window X,Y,W,H` | 窗口开在哪里、多大——给每次都得一样的图片用 |
| `--write-icon PATH` | 把应用图标写成一张 PNG，然后退出 |
| `--icon-size N` | 那张图的边长，16 到 2,048（默认 1,024） |

## 在终端里出报告

`--headless` 是给脚本和 SSH 用的：读一个目录，打印分布，什么都不写。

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
给自测和性能测量用。换任何目录都行。

可以给出多个目录；`--depth 2` 会把每个目录再多展开一层。每一层列出最大的 20 项；
每项旁边的那根条，长度按它占的份额来，最多 24 格。不是目录的路径会被跳过，
并说明一声。

## 退出状态

| 码 | 什么时候 |
|---|---|
| `0` | 一切正常：扫到了目录，窗口被关掉，或者问的是帮助和版本 |
| `1` | snout 做不到被要求的事：窗口开不了，图标写不了，或者自测发现了不对的地方 |
| `2` | 命令行有错——不认识的选项、缺一个值、`--demo` 或 `--showcase` 搭错了伴、`--bench` 或 `--headless` 没给目录——或者一个目录都没扫到 |

## 可执行文件在哪

- 从发布版安装的：`/Applications/snout.app/Contents/MacOS/snout`。开窗口和跑命令行
  用的是同一个文件。
- 从源码编译的：`./target/release/snout`。

## 环境变量

| 变量 | 作用 |
|---|---|
| `SNOUT_DEBUG=1` | 在 stderr 输出诊断信息。默认关闭——snout 从不写日志、历史或设置文件。打开后它会打印你扫描的路径，贴到别处之前先看一眼 |
| `SNOUT_WALKER=jwalk` | 用可移植的扫描器代替 `getattrlistbulk`。字节总数一样，速度慢一些 |
| `SNOUT_WORKERS=N` | 扫描线程数，1 到 256 之间；超出的数被拉到离它最近的那一端。默认：每核一个，4 到 16 之间 |
| `SNOUT_BULKBUF=N` | 每次读取目录的缓冲区字节数，4 KiB 到 4 MiB 之间。默认：64 KiB |

`SNOUT_WALKER`、`SNOUT_WORKERS` 和 `SNOUT_BULKBUF` 是用来测量的，不是用来调优的：
默认值下 snout 已经是把盘读得多快读多快。snout 内置的每一个数字，见[上限](./limits)。

项目自己的脚本还读另外两个：`SNOUT_BIN`，脚本运行的二进制，用来代替
`target/release/snout`；`SNOUT_SELFTEST_LIMIT`，`scripts/ci-selftest.sh` 让自测的
一遍跑多少秒——默认 480。
