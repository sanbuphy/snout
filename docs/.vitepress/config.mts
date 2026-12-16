// The documentation site, https://sanbuphy.github.io/snout/.
//
// English is the root of this folder; Chinese is in zh-CN/. Both languages have
// the same pages in the same order, so each section is written once below and
// read by both. Nothing here is part of the app: `npm ci && npm run docs:build`
// in this folder makes the site into .vitepress/dist.

import { defineConfig, type DefaultTheme } from 'vitepress'

const repo = 'https://github.com/sanbuphy/snout'
const site = 'https://sanbuphy.github.io/snout/'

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
  { slug: 'sizes', en: 'How sizes are counted', zh: '大小是怎么算的' },
  { slug: 'performance', en: 'How fast', zh: '有多快' },
  { slug: 'privacy', en: 'Privacy', zh: '隐私' },
  { slug: 'faq', en: 'Questions and answers', zh: '常见问题' },
]

const contributing: Page[] = [
  { slug: '', en: 'Ways to contribute', zh: '参与贡献的方式' },
  { slug: 'setup', en: 'Development setup', zh: '开发环境' },
  { slug: 'testing', en: 'Tests and checks', zh: '测试与检查' },
  { slug: 'performance', en: 'Making snout faster', zh: '让 snout 更快' },
  { slug: 'windows-and-linux', en: 'Windows and Linux', zh: 'Windows 与 Linux' },
  { slug: 'pictures', en: 'The demo disk and the pictures', zh: '演示盘与文档里的图片' },
  { slug: 'releases', en: 'Cutting a release', zh: '发布新版本' },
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
  }
}

export default defineConfig({
  title: 'snout',
  description:
    'Sniff out what’s eating your disk — a lightweight, high-performance treemap disk-usage analyzer for macOS.',
  lang: 'en-US',
  base: '/snout/',
  sitemap: { hostname: site },
  lastUpdated: true,
  cleanUrls: true,
  // the animations are megabytes each: one is fetched when it comes into view
  markdown: { image: { lazyLoading: true } },
  // a favicon in `head` is not given the base by itself
  head: [['link', { rel: 'icon', type: 'image/png', href: '/snout/icon.png' }]],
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
      link: '/zh-CN/',
      description: '嗅出是谁吃掉了你的磁盘 —— 轻量、高性能的 macOS 树图磁盘空间分析器。',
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
