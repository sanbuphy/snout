# 显示选项与外观

![显示选项菜单](../../screenshots/dark-options.png)

打开工具栏的 `…` 菜单：

- **Show Files**——把文件铺成小格子。关掉后只铺目录：看到的是磁盘的结构，没有那些
  细碎的东西。
- **Show Free Space**——整盘扫描时，把这块卷的未用空间画成一块斜纹区。
- **Appearance**——**System**、**Light** 或 **Dark**。System 跟随「系统设置」里的设置。
- **Theme**——七套地图和强调色的配色。每个色板就是这套主题下地图的缩影；菜单不关，
  地图在它后面当场变色。各套是什么样，见下面的[「主题」](#主题)。
- **Merge Items Smaller Than**——**Off**、**4 px**、**8 px**、**16 px** 或 **32 px**。
  边长小于这个数的项，和兄弟项一起画成点阵块。调大，名字更显眼；调小，更多的项会
  一个一个画出来。

改动立刻生效，也从不保存：snout 不留痕迹。每个新窗口都是同一个样子——显示文件、
显示剩余空间、跟随系统的外观、System 主题。

## 主题

一套主题定的是地图上每种文件的颜色、地图底色的一点色调，以及——其中四套——强调色。
snout 自带七套：

| 主题 | 地图 | 强调色 |
|---|---|---|
| **System** | 每种文件一种颜色，一直以来的样子 | 「系统设置」里选的那个 |
| **Pastel** | System 的色相，更柔 | 跟随系统 |
| **Vivid** | System 的色相，更艳 | 跟随系统 |
| **Ocean** | 蓝和青绿，底色偏海军蓝 | 蓝 |
| **Autumn** | 琥珀、红和橄榄，底色偏暖 | 橙 |
| **Berry** | 紫和洋红，底色偏梅紫 | 紫 |
| **Graphite** | 只有灰，十档灰 | 灰 |

每套都有深色、浅色两种外观。侧栏、工具栏和弹窗还是 macOS 自己的样子：主题只管地图，
以及用强调色画的那些东西——按钮、选中项、焦点环。

<div class="themes">

![演示盘，Ocean 主题](../../screenshots/dark-ocean.png)

![演示盘，Autumn 主题](../../screenshots/dark-autumn.png)

![演示盘，Berry 主题](../../screenshots/dark-berry.png)

![演示盘，Graphite 主题](../../screenshots/dark-graphite.png)

</div>

*Ocean、Autumn、Berry、Graphite，深色外观。*

命令行里，`--style NAME` 指定这一次运行的主题，`--theme light` 或 `--theme dark` 指定
外观——后面这个选项在主题出现之前就这么叫了，名字留着不动。

## 其余的外观

系统字体和 SF Symbols 来自 macOS，没什么可设的。强调色也是——在跟随系统的那几套主题里。
