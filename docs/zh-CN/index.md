---
layout: home
title: snout —— 嗅出是谁吃掉了你的磁盘
titleTemplate: false
description: 嗅出是谁吃掉了你的磁盘。macOS 上的树图磁盘空间分析器——轻量、快速、高性能：用 GPU 渲染，默认无痕。

hero:
  name: snout
  text: 嗅出是谁吃掉了你的磁盘。
  tagline: macOS 上的树图磁盘空间分析器——轻量、快速、高性能：用 GPU 渲染，默认无痕。
  actions:
    - theme: brand
      text: 快速上手
      link: /zh-CN/guide/getting-started
    - theme: alt
      text: 下载 macOS 版
      link: https://github.com/sanbuphy/snout/releases/latest

features:
  - title: 快
    details: 每秒约 50 万个文件和目录，整盘几秒扫完；扫描过程中地图照样跟得上。
    link: /zh-CN/reference/performance
    linkText: 有多快
  - title: 准
    details: 大小按磁盘上实际分配的块计算，也就是 du 打印的那个数。每个版本发布前都和 <code>du -l</code> 逐字节核对。
    link: /zh-CN/reference/sizes
    linkText: 大小是怎么算的
  - title: 默认无痕
    details: 不写日志、不留历史、不存设置、不联网。关掉窗口就什么都不剩。
    link: /zh-CN/reference/privacy
    linkText: 它会碰什么、不碰什么
  - title: macOS 原生
    details: 系统字体、SF Symbols、你选的强调色；地图另有七套主题。深色浅色跟随系统。
    link: /zh-CN/guide/window
    linkText: 窗口一览
  - title: 安全
    details: 删除走废纸篓并且先确认；打开文件也会先问。
    link: /zh-CN/guide/clean-up
    linkText: 腾出空间
  - title: 轻量
    details: 一个约 13 MB 的可执行文件，别的什么都没有。MIT 许可——没有账号，没有弹窗。
    link: /zh-CN/guide/getting-started
    linkText: 安装
---

<div class="shot">

![整块磁盘边读边铺开](../gif/scan.gif)

<p class="caption">真实的界面，按它本来的速度播放；盘是 snout 在内存里现编的——<a href="./guide/demo-disk">演示盘</a>。</p>

<p class="caption">这套页面描述的是 <code>main</code> 上的 snout，也就是下一个版本里会有的东西。最新的版本永远在 <a href="https://github.com/sanbuphy/snout/releases/latest">releases/latest</a>；每个版本改了什么，见<a href="./changelog">更新日志</a>。</p>

</div>

## 动起来看

<div class="clips">

<figure>

![点进两级目录，再按两次 ⌘↑ 退出来](../gif/zoom.gif)

<figcaption><a href="./guide/zoom">缩放而不是跳转。</a> 点目录钻进去，<kbd>Esc</kbd> 出来；旧地图动画过渡到新地图，不会迷路。</figcaption>

</figure>

<figure>

![搜 vmdk：结果按大小排列，地图上的命中项描边](../gif/search.gif)

<figcaption><a href="./guide/search">边打字边搜。</a> <kbd>⌘F</kbd>，结果按大小排在前面，地图上每一处命中都描了边；<kbd>Enter</kbd> 跳到最大的那个。</figcaption>

</figure>

<figure>

![右键菜单、确认框，然后地图原地更新](../gif/trash.gif)

<figcaption><a href="./guide/clean-up">点了确认，才进废纸篓。</a> 右键、确认，地图原地更新。没有永久删除，也没有哪一步不经过确认。</figcaption>

</figure>

</div>

## 为什么叫「snout」？

snout 是口鼻，嗅出藏着的东西。这一个，嗅出是谁占着你磁盘上的空间。
