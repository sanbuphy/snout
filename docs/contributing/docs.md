---
description: How these pages are built and written, and how to add one.
---

# Improving these docs

A sentence that is unclear is a bug in these pages, and the fix is a pull
request. So is a step that is missing, and so is a translation.

## See them as they will be

The site is [VitePress](https://vitepress.dev). Node 20 or later is needed for
it, and for nothing else in the repository:

```sh
cd docs
npm ci
npm run docs:dev       # http://localhost:5173/snout/
npm run docs:build     # into docs/.vitepress/dist — and it fails on a dead link
npm run docs:check     # reads the pages that were built, and fails on a link that leads nowhere
npm run docs:preview   # serves what was built
```

`docs:build` checks every internal link, in both languages, and fails on one
that leads nowhere. It reads the markdown. A link written as HTML inside a
page — `<a href="…">` — is neither checked by it nor given the site's base,
so write those relative, `./guide/zoom`, and let `docs:check` read the built
pages: it fails on a link without the base, which works on a developer's
machine and is a missing page once the site is published. The Docs workflow
runs both.

## How they are made

```text
docs/
  .vitepress/config.mts    both languages' menus, written once: each page's title in English and in Chinese
  .vitepress/theme/        the look: VitePress's theme, the colours of the app, the system font
  .vitepress/check-links.mjs   reads the built pages, link by link: docs:check
  index.md                 the home page
  guide/ reference/ contributing/   the pages, in English
  zh-CN/                   the same pages, in Chinese, in the same order
  changelog.md             reads ../CHANGELOG.md when the site is built
  public/icon.png          the app's icon, for the tab and the corner of the page
  public/robots.txt        lets every crawler in, and points at the sitemap
  public/share.png        the picture of a link to the site, on a card
  404.md                   the page for an address that leads nowhere; zh-CN/404.md is its twin
  gif/ screenshots/        the pictures — all made on the demo disk
```

The site is published at <https://sanbuphy.github.io/snout/> by the Docs
workflow, from every push to `main`. On a pull request it only builds, to check
the links.

VitePress 1.6 asks for Vite 5, and Vite 5 carries security advisories its line
will not see fixed. `package.json` puts Vite 6 in its place (`overrides`): the
site it builds is the same, and `npm audit` is clean. When VitePress asks for a
current Vite of its own, the override goes.

## Writing

- Short sentences. Say what happens, then why.
- Show it: an animation or a still from `docs/gif/` or `docs/screenshots/`,
  made on the demo disk only — [the demo disk and the pictures](./pictures).
- No path, user name or file name of yours — in text as little as in a
  picture. `~/Library`, `/Applications` and `DemoDisk` are enough to say
  anything a page needs to say.
- A page in one language has its twin in the other. Add both, or say in the
  pull request that the other is wanted.
- Every page begins with a `description` — one sentence, in the front matter,
  for the preview of a link and for a line of a search result. In both
  languages, and in the words of that language: not the English one twice.
- Say what is, not what is planned. A page describes the program as it is on
  `main`; a feature that is not there yet belongs in an issue.

## Adding a page

1. Write `docs/SECTION/page.md`, and `docs/zh-CN/SECTION/page.md`.
2. Add one line to that section's table in `docs/.vitepress/config.mts`:

   ```ts
   { slug: 'page', en: 'Title', zh: '标题' },
   ```

   or the page is reachable only through its link.
3. Link to it from the page that comes before it.

## Another language

Copy `docs/zh-CN/` to `docs/LL/`, give it a `locales` entry in
`docs/.vitepress/config.mts`, and translate page by page. The pictures are
shared, and so is the changelog.
