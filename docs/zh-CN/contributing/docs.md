---
description: 这些页面是怎么搭、怎么写的，以及怎么加一页。
---

# 完善这份文档

一句读不顺的话，是这些页面里的一个 bug，修它的办法是一个 pull request。
缺了一步是，翻译也是。

## 在它将要呈现的地方看它

这个站点用的是 [VitePress](https://vitepress.dev)。整个仓库里只有它需要 Node（20 或更高版本）：

```sh
cd docs
npm ci
npm run docs:dev       # http://localhost:5173/snout/
npm run docs:build     # 构建到 docs/.vitepress/dist——遇到死链会失败
npm run docs:check     # 读构建出来的页面，碰到指向不存在之处的链接就失败
npm run docs:preview   # 预览构建好的站点
```

`docs:build` 会检查两种语言里的每一个站内链接，碰到一个指向不存在之处的就失败。
它读的是 markdown。直接以 HTML 写进页面的链接——`<a href="…">`——它既不检查，
也不给加上站点的基础路径，所以这类链接要写成相对的，`./guide/zoom`，再让
`docs:check` 去读构建出来的页面：缺了基础路径的链接在开发机上能用，站点一发布
就是一页不存在的东西，它会因此失败。Docs 工作流两样都跑。

## 它是怎么搭的

```text
docs/
  .vitepress/config.mts    两种语言的菜单只写一遍：每一页的英文和中文标题
  .vitepress/theme/        外观：VitePress 的主题、应用的颜色、系统字体
  .vitepress/check-links.mjs   读构建出来的页面，逐个链接地读：docs:check
  index.md                 首页
  guide/ reference/ contributing/   各个页面，英文
  zh-CN/                   同样的页面，中文，同样的顺序
  changelog.md             构建站点时读取 ../CHANGELOG.md
  public/icon.png          应用的图标，用在标签页和页面的角上
  public/robots.txt        放所有的爬虫进来，并指向站点地图
  public/share.png        指向站点的链接在卡片上的那张图
  404.md                   地址不通时到的那个页面；zh-CN/404.md 是它的对应
  gif/ screenshots/        图片——全部在演示盘上制作
```

站点由 Docs 工作流发布在 <https://sanbuphy.github.io/snout/>，每次推送到 `main`
都会重新构建。在 pull request 上它只构建不发布，用来检查链接。

VitePress 1.6 要的是 Vite 5，而 Vite 5 带着几条安全公告，这一支不会再修。
`package.json` 用 `overrides` 换成了 Vite 6：构建出来的站点一模一样，`npm audit`
是干净的。等 VitePress 自己要上新的 Vite，这个覆盖就去掉。

## 怎么写

- 短句子。先说发生了什么，再说为什么。
- 演出来：一张 `docs/gif/` 或 `docs/screenshots/` 里的动图或截图，
  只能在演示盘上做——见[演示盘与文档里的图片](./pictures)。
- 不出现你的路径、用户名或文件名——文字里和图片里一样。`~/Library`、
  `/Applications` 和 `DemoDisk`，足够把一页需要说的都说清楚。
- 一种语言里的一页，在另一种语言里有它的对应。两页一起加，
  或者在 pull request 里说明另一页求认领。
- 每一页开头都有一句 `description`——写在 front matter 里的一句话，给链接的预览和
  搜索结果的一行用。两种语言都要有，而且要用那种语言自己的话写：不是把英文的再放一遍。
- 写「现在是什么样」，不写「打算是什么样」。一页描述的是 `main` 上的程序；
  还没有的功能，属于某个 issue。

## 加一页

1. 写 `docs/SECTION/page.md`，和 `docs/zh-CN/SECTION/page.md`。
2. 在 `docs/.vitepress/config.mts` 里那一节的表里加一行：

   ```ts
   { slug: 'page', en: 'Title', zh: '标题' },
   ```

   不加的话，这一页只能通过别的页面上的链接到达。
3. 在它前面那一页里加上指向它的链接。

## 再加一种语言

把 `docs/zh-CN/` 复制成 `docs/LL/`，在 `docs/.vitepress/config.mts` 的 `locales`
里加上它，然后一页一页翻译。图片是共用的，更新日志也是。
