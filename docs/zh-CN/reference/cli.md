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
| `--selftest` | 自己驱动界面并报告结果，给项目自己的检查用——见[测试与检查](../contributing/testing)。它会把给定目录里的一个文件移进废纸篓，再放回去 |
| `--help`、`--version` | 帮助；版本。简写是 `-h` 和 `-V` |

`--demo` 不能和 `--headless`、`--bench` 或 `--selftest` 一起用：它是一扇窗口，
里面是一块并不存在的盘。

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

可以给出多个目录；`--depth 2` 会把每个目录再多展开一层。不是目录的路径会被跳过，
并说明一声。

退出状态：扫到了目录时是 `0`；一个都没扫到，或选项有错时是 `2`。

## 可执行文件在哪

- 从发布版安装的：`/Applications/snout.app/Contents/MacOS/snout`。开窗口和跑命令行
  用的是同一个文件。
- 从源码编译的：`./target/release/snout`。

## 环境变量

| 变量 | 作用 |
|---|---|
| `SNOUT_DEBUG=1` | 在 stderr 输出诊断信息。默认关闭——snout 从不写日志、历史或设置文件。打开后它会打印你扫描的路径，贴到别处之前先看一眼 |
| `SNOUT_WALKER=jwalk` | 用可移植的扫描器代替 `getattrlistbulk`。字节总数一样，速度慢一些 |
| `SNOUT_WORKERS=N` | 扫描线程数。默认：每核一个，4 到 16 之间 |
| `SNOUT_BULKBUF=N` | 每次读取目录的缓冲区字节数。默认：64 KiB |
