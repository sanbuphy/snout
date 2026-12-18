// The documentation site, https://sanbuphy.github.io/snout/.
//
// English is the root of this folder; Chinese is in zh-CN/. Both languages have
// the same pages in the same order, so each section is written once below and
// read by both. Nothing here is part of the app: `npm ci && npm run docs:build`
// in this folder makes the site into .vitepress/dist.

import { existsSync } from 'node:fs'
import { resolve } from 'node:path'
import { defineConfig, type DefaultTheme, type HeadConfig } from 'vitepress'

const repo = 'https://github.com/sanbuphy/snout'
const site = 'https://sanbuphy.github.io/snout/'

/** The one address of a page: `guide/zoom.md` is `…/snout/guide/zoom`, `index.md` the site's own. */
function address(file: string): string {
  return site + file.replace(/(^|\/)index\.md$/, '$1').replace(/\.md$/, '')
}

/** One page of the site, in both languages. `slug: ''` is a section's own front page. */
type Page = { slug: string; en: string; zh: string }

const guide: Page[] = [
  { slug: 'getting-started', en: 'Getting started', zh: '快速上手' },
  { slug: 'window', en: 'The window', zh: '窗口一览' },
  { slug: 'scanning', en: 'Scanning', zh: '扫描' },
  { slug: 'map', en: 'Reading the map', zh: '读懂地图' },
  { slug: 'zoom', en: 'Zoom and navigate', zh: '缩放与导航' },
  { slug: 'search', en: 'Search', zh: '搜索' },
  { slug: 'contents', en: 'The contents browser', zh: '内容列表' },
  { slug: 'file-types', en: 'File types', zh: '文件类型' },
  { slug: 'clean-up', en: 'Freeing space, safely', zh: '安全地腾出空间' },
  { slug: 'options', en: 'View options and appearance', zh: '显示选项与外观' },
  { slug: 'demo-disk', en: 'The demo disk', zh: '演示盘' },
]

const reference: Page[] = [
  { slug: 'cli', en: 'Command line', zh: '命令行' },
  { slug: 'shortcuts', en: 'Keyboard and mouse', zh: '键盘与鼠标' },
  { slug: 'menus', en: 'Menus', zh: '菜单' },
  { slug: 'sizes', en: 'How sizes are counted', zh: '大小是怎么算的' },
  { slug: 'file-types', en: 'File types', zh: '文件类型' },
  { slug: 'performance', en: 'How fast', zh: '有多快' },
  { slug: 'limits', en: 'Limits', zh: '上限' },
  { slug: 'accessibility', en: 'Accessibility', zh: '无障碍' },
  { slug: 'privacy', en: 'Privacy', zh: '隐私' },
  { slug: 'security', en: 'Security', zh: '安全' },
  { slug: 'compatibility', en: 'Compatibility', zh: '兼容性' },
  { slug: 'releases', en: 'Releases and updates', zh: '版本与更新' },
  { slug: 'faq', en: 'Questions and answers', zh: '常见问题' },
  { slug: 'troubleshooting', en: 'When something goes wrong', zh: '出问题时' },
  { slug: 'diagnostics', en: 'Diagnostics', zh: '诊断' },
]

const contributing: Page[] = [
  { slug: '', en: 'Ways to contribute', zh: '参与贡献的方式' },
  { slug: 'setup', en: 'Development setup', zh: '开发环境' },
  { slug: 'architecture', en: 'Architecture', zh: '架构' },
  { slug: 'conventions', en: 'Conventions', zh: '约定' },
  { slug: 'testing', en: 'Tests and checks', zh: '测试与检查' },
  { slug: 'performance', en: 'Making snout faster', zh: '让 snout 更快' },
  { slug: 'windows-and-linux', en: 'Windows and Linux', zh: 'Windows 与 Linux' },
  { slug: 'pictures', en: 'The demo disk and the pictures', zh: '演示盘与文档里的图片' },
  { slug: 'releases', en: 'Cutting a release', zh: '发布新版本' },
  { slug: 'governance', en: 'Governance', zh: '治理' },
  { slug: 'docs', en: 'Improving these docs', zh: '完善这份文档' },
]

type Lang = 'en' | 'zh'

/** Where a language's pages live: English at the root, Chinese under zh-CN. */
const root: Record<Lang, string> = { en: '', zh: '/zh-CN' }

const sections = [
  ['guide', guide],
  ['reference', reference],
  ['contributing', contributing],
] as const

function items(pages: readonly Page[], section: string, lang: Lang): DefaultTheme.SidebarItem[] {
  return pages.map(({ slug, [lang]: text }) => ({ text, link: `${root[lang]}/${section}/${slug}` }))
}

function sidebars(lang: Lang): DefaultTheme.SidebarMulti {
  const out: DefaultTheme.SidebarMulti = {}
  for (const [name, pages] of sections) {
    out[`${root[lang]}/${name}/`] = [{ items: items(pages, name, lang) }]
  }
  return out
}

const words = {
  en: {
    guide: 'Guide',
    reference: 'Reference',
    contributing: 'Contributing',
    changelog: 'Changelog',
    edit: 'Edit this page on GitHub',
    prev: 'Previous',
    next: 'Next',
    outline: 'On this page',
    lastUpdated: 'Last updated',
    menu: 'Menu',
    backToTop: 'Back to top',
    lang: 'Switch language',
    appearance: 'Appearance',
    light: 'Switch to light appearance',
    dark: 'Switch to dark appearance',
    notFound: {
      title: 'Not on this disk',
      quote:
        'The page at this address is not here. It may have moved, or the link may be wrong. ' +
        'The search box above finds the one you were after.',
      linkLabel: 'Back home',
      linkText: 'Back home',
    },
    footer:
      'Released under the <a href="' +
      repo +
      '/blob/main/LICENSE" target="_blank" rel="noopener">MIT License</a>.',
    copyright: 'Copyright © 2026 sanbuphy',
  },
  zh: {
    guide: '使用指南',
    reference: '参考',
    contributing: '参与贡献',
    changelog: '更新日志',
    edit: '在 GitHub 上编辑此页',
    prev: '上一页',
    next: '下一页',
    outline: '本页内容',
    lastUpdated: '最后更新',
    menu: '菜单',
    backToTop: '回到顶部',
    lang: '切换语言',
    appearance: '外观',
    light: '切换为浅色外观',
    dark: '切换为深色外观',
    notFound: {
      title: '这块盘上没有',
      quote: '这个地址没有页面。它可能搬走了，也可能是链接写错了。用上方的搜索框，能找到你要的那一页。',
      linkLabel: '回首页',
      linkText: '回首页',
    },
    footer:
      '基于 <a href="' +
      repo +
      '/blob/main/LICENSE" target="_blank" rel="noopener">MIT 许可</a> 发布。',
    copyright: '版权所有 © 2026 sanbuphy',
  },
}

function nav(lang: Lang): DefaultTheme.NavItem[] {
  const t = words[lang]
  return [
    { text: t.guide, link: `${root[lang]}/guide/getting-started`, activeMatch: `${root[lang]}/guide/` },
    { text: t.reference, link: `${root[lang]}/reference/cli`, activeMatch: `${root[lang]}/reference/` },
    { text: t.contributing, link: `${root[lang]}/contributing/`, activeMatch: `${root[lang]}/contributing/` },
    { text: t.changelog, link: `${root[lang]}/changelog` },
  ]
}

/** What the theme says around a page, in one language. */
function theme(lang: Lang): DefaultTheme.Config {
  const t = words[lang]
  return {
    nav: nav(lang),
    sidebar: sidebars(lang),
    editLink: { pattern: `${repo}/edit/main/docs/:path`, text: t.edit },
    footer: { message: t.footer, copyright: t.copyright },
    outline: { level: [2, 3], label: t.outline },
    docFooter: { prev: t.prev, next: t.next },
    lastUpdated: { text: t.lastUpdated },
    darkModeSwitchLabel: t.appearance,
    lightModeSwitchTitle: t.light,
    darkModeSwitchTitle: t.dark,
    sidebarMenuLabel: t.menu,
    returnToTopLabel: t.backToTop,
    langMenuLabel: t.lang,
    // what a missing page says, in the language of the path it was missing from
    notFound: t.notFound,
  }
}

export default defineConfig({
  title: 'snout',
  description:
    'Sniff out what’s eating your disk — a lightweight, high-performance treemap disk-usage analyzer for macOS.',
  lang: 'en-US',
  base: '/snout/',
  sitemap: {
    hostname: site,
    // the page for an address that leads nowhere is no place to send a crawler
    transformItems: items => items.filter(item => !/(^|\/)404$/.test(item.url)),
  },
  lastUpdated: true,
  cleanUrls: true,
  // the animations are megabytes each: one is fetched when it comes into view
  markdown: { image: { lazyLoading: true } },
  // a favicon in `head` is not given the base by itself
  head: [['link', { rel: 'icon', type: 'image/png', href: '/snout/icon.png' }]],
  // what a link to the site turns into when it is pasted somewhere — a card
  // with the name, a line about it, and a picture of the map, one made on the
  // demo disk like every picture here — and what a search engine is told:
  // the one address of a page and where its twin in the other language is
  async transformHead({ pageData, siteConfig }) {
    const file = pageData.relativePath
    const zh = file.startsWith('zh-CN/')
    const home = file === (zh ? 'zh-CN/index.md' : 'index.md')
    const twin = zh ? file.slice('zh-CN/'.length) : `zh-CN/${file}`
    const missing = file === '404.md' || file === 'zh-CN/404.md'
    // the page has a title of its own; a page says which page it is
    const title = home
      ? zh
        ? 'snout —— 嗅出是谁吃掉了你的磁盘'
        : 'snout — Sniff out what’s eating your disk'
      : `${pageData.title}${zh ? ' —— ' : ' — '}snout`
    const text = zh
      ? 'macOS 上的树图磁盘空间分析器——轻量、快速、高性能：用 GPU 渲染，默认无痕。'
      : 'A lightweight, high-performance treemap disk-usage analyzer for macOS.'
    // a page says what it is in one line, in its own front matter; a page
    // without one — the home pages have theirs — is given the site's line
    const description = pageData.description || text
    // the share image: a still of the map, on the demo disk, served by the
    // site itself — an address elsewhere would answer a crawler with a redirect
    const image = site + 'share.png'
    const head: HeadConfig[] = [
      ['meta', { property: 'og:type', content: 'website' }],
      ['meta', { property: 'og:site_name', content: 'snout' }],
      ['meta', { property: 'og:title', content: title }],
      ['meta', { property: 'og:description', content: description }],
      ['meta', { property: 'og:locale', content: zh ? 'zh_CN' : 'en_US' }],
      ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
      ['meta', { property: 'og:image', content: image }],
      // the size of it, for a card to be laid out before the image arrives
      ['meta', { property: 'og:image:width', content: '1040' }],
      ['meta', { property: 'og:image:height', content: '680' }],
      [
        'meta',
        {
          property: 'og:image:alt',
          content: zh
            ? 'snout 里一块磁盘的地图：整块磁盘边读边铺开，用的是为演示现编的一块盘'
            : 'The map of a disk in snout: a whole disk filling in while it is read, on a disk made up for the purpose',
        },
      ],
      // a card on a service that reads these rather than the ones above
      ['meta', { name: 'twitter:title', content: title }],
      ['meta', { name: 'twitter:description', content: description }],
      ['meta', { name: 'twitter:image', content: image }],
    ]
    if (missing) {
      head.push(['meta', { name: 'robots', content: 'noindex' }])
      return head
    }
    head.push(
      ['link', { rel: 'canonical', href: address(file) }],
      ['meta', { property: 'og:url', content: address(file) }],
      ['link', { rel: 'alternate', hreflang: zh ? 'zh-CN' : 'en-US', href: address(file) }],
    )
    if (existsSync(resolve(siteConfig.srcDir, twin))) {
      head.push(
        ['link', { rel: 'alternate', hreflang: zh ? 'en-US' : 'zh-CN', href: address(twin) }],
        ['meta', { property: 'og:locale:alternate', content: zh ? 'en_US' : 'zh_CN' }],
      )
    }
    return head
  },
  themeConfig: {
    siteTitle: 'snout',
    logo: '/icon.png',
    socialLinks: [{ icon: 'github', link: repo }],
    search: { provider: 'local' },
    ...theme('en'),
  },
  locales: {
    root: { label: 'English', lang: 'en-US' },
    'zh-CN': {
      label: '简体中文',
      lang: 'zh-CN',
      description: '嗅出是谁吃掉了你的磁盘 —— 轻量、快速、高性能的 macOS 树图磁盘空间分析器。',
      themeConfig: {
        ...theme('zh'),
        search: {
          provider: 'local',
          options: {
            translations: {
              button: { buttonText: '搜索文档', buttonAriaLabel: '搜索文档' },
              modal: {
                displayDetails: '显示详细列表',
                resetButtonTitle: '清除查询条件',
                backButtonTitle: '返回',
                noResultsText: '无法找到相关结果',
                footer: {
                  selectText: '选择',
                  selectKeyAriaLabel: '回车',
                  navigateText: '切换',
                  closeText: '关闭',
                  closeKeyAriaLabel: 'esc',
                },
              },
            },
          },
        },
      },
    },
  },
})
