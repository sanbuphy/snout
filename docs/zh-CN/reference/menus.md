---
description: snout 菜单栏里的每一个菜单——每一项做什么、带哪个按键、什么时候能选。
---

# 菜单

菜单栏是 macOS 自己的：**snout**、**File**、**Edit**、**View**、**Window** 和
**Help**。里面没有哪一项是窗口里东西的另一份拷贝。勾选、变灰的项目，还有那个会变的标题，
都是每当应用状态变化时，照着状态本身改过来的——所以菜单项做的事，就是窗口里同一个按键
做的事，走的是同一段代码。

## snout

| 项目 | 按键 | 作用 |
|---|---|---|
| About snout | | 「关于」面板：名称、版本和许可 |
| Services | | 别的应用的服务，和所有应用一样 |
| Hide snout | `⌘H` | 隐藏窗口。应用还在运行，扫描也在继续 |
| Hide Others | `⌥⌘H` | 隐藏其余所有应用 |
| Show All | | 把别的应用都显示回来 |
| Quit snout | `⌘Q` | 退出。正在进行的扫描随之停下，也不会有做了一半的东西留下：它从不写任何文件 |

Hide、Hide Others、Show All 和 Quit 是 macOS 自己的菜单项。

## File

| 项目 | 按键 | 作用 | 什么时候能选 |
|---|---|---|---|
| Rescan | `⌘R` | 把屏幕上的位置重新读一遍——地图正显示的那个；地图空着时，是侧栏里的第一个 | 只要打开着一个位置——哪怕它还在扫描——并且没有文本框正在输入 |
| Stop Scan | | 停掉所有正在进行的扫描：和状态栏里的 **Stop** 是一回事。已经读到的留在地图上，**Rescan** 会读完剩下的 | 只在扫描进行时，并且没有文本框正在输入 |
| Close Window | `⌘W` | 关掉窗口。什么也不留下 | 总是可以 |

## Edit

| 项目 | 按键 |
|---|---|
| Undo | `⌘Z` |
| Redo | `⇧⌘Z` |
| Cut | `⌘X` |
| Copy | `⌘C` |
| Paste | `⌘V` |
| Select All | `⌘A` |

只有在文本框里有键盘输入时它们才是活的——路径框、搜索框，或者 Contents 窗口的筛选框——
并且只作用于那个框。其余时候它们是灰的，连按键都不带：macOS 把按键先交给菜单栏，再交给
窗口，变灰的项目也不例外，一个灰掉的 *Copy* 会把 `⌘C` 从地图那里永远拿走。现在，
在地图上按 `⌘C` 复制的是指针下的那个文件。

## View

[显示选项](../guide/options)——和工具栏的 `…` 菜单是同一批，顺序也相同。每一组里有一项打着勾。

| 项目 | 按键 | 作用 |
|---|---|---|
| Show Files | | 地图上画着文件时打勾；一开始就是画的 |
| Show Free Space | | 画着卷上未用的空间时打勾；一开始就是画的 |
| Show Sidebar | `⌃⌘S` | 隐藏侧栏，或者再显示出来 |
| Appearance ▸ | | **System**、**Light** 或 **Dark** |
| Theme ▸ | | **System**、**Pastel**、**Vivid**、**Ocean**、**Autumn**、**Berry** 或 **Graphite** |
| Merge Items Smaller Than ▸ | | **Off**、**4 px**、**8 px**（一开始的值）、**16 px** 或 **32 px** |
| Enter Full Screen | `⌃⌘F` | 在全屏里，这一项写成 **Exit Full Screen** |

这些都不保存。新开一个 snout，一切从默认值开始。

## Window

| 项目 | 按键 | 作用 |
|---|---|---|
| Minimize | `⌘M` | 把窗口收进程序坞，和所有应用一样 |
| Zoom | | 窗口放到最大，或者回到原来的大小 |

## Help

| 项目 | 作用 |
|---|---|
| snout Documentation | 打开这套文档 |
| Ask a Question | 打开项目的 Discussions |
| Report a Problem… | 打开 issue 的选择页：一个表单报 bug，一个提想法 |

只有这三项会打开网页，而且是默认浏览器去打开：snout 自己不建立任何连接。
