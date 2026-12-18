// Checks the site once it is built, and fails the build when a page leads
// somewhere that is not there:
//
//   node .vitepress/check-links.mjs [folder of the build]
//
// VitePress checks the links written in the markdown, and gives the site's
// base to them. A link written as HTML inside a page is beneath both, and one
// of those without the base led, once published, to a page that does not
// exist. So this reads what was built — every page's links, pictures,
// anchors and head — rather than what was written.

import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs'
import { dirname, join, relative, resolve, sep } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const dist = resolve(process.argv[2] ?? join(here, 'dist'))
const base = /base:\s*'([^']+)'/.exec(readFileSync(join(here, 'config.mts'), 'utf8'))?.[1]
if (!base) {
  console.error('check-links: the base of the site is not written in config.mts')
  process.exit(2)
}
const prefix = base.replace(/\/$/, '')
// where the site is published: a page writes that address for a crawler, in
// its canonical link and in the tags of a link preview, and what it leads to
// is in the build the same as if it were written relative
const siteOrigin = new URL(/const site = '([^']+)'/.exec(readFileSync(join(here, 'config.mts'), 'utf8'))?.[1] ?? '').origin

/** Every file under a folder; a folder named in `skip` is not gone into. */
function files(folder, out = [], skip = []) {
  for (const name of readdirSync(folder)) {
    if (skip.includes(name)) continue
    const path = join(folder, name)
    if (statSync(path).isDirectory()) files(path, out, skip)
    else out.push(path)
  }
  return out
}

/** The pages as they are written: every `.md` of the documentation, neither the build nor what the build is made with among them. */
function sources() {
  return files(join(here, '..'), [], ['node_modules', '.vitepress', 'dist']).filter(path => path.endsWith('.md'))
}

/** The address of a built page, the base included: guide/zoom.html is /snout/guide/zoom. */
function addressOf(path) {
  const rel = relative(dist, path).split(sep).join('/')
  if (rel === 'index.html') return prefix + '/'
  if (rel.endsWith('/index.html')) return `${prefix}/${rel.slice(0, -'index.html'.length)}`
  if (rel.endsWith('.html')) return `${prefix}/${rel.slice(0, -'.html'.length)}`
  return `${prefix}/${rel}`
}

/** The file an address of the site leads to; the address comes without the base. */
function fileFor(tail) {
  const t = decodeURIComponent(tail)
  if (t === '') return join(dist, 'index.html')
  if (t.endsWith('/')) return join(dist, t, 'index.html')
  const candidate = join(dist, t)
  if (existsSync(candidate)) return candidate
  if (existsSync(candidate + '.html')) return candidate + '.html'
  return candidate
}

/**
 * Where a URL written on a page leads: [file, anchor], file "outside" when
 * the URL leaves the site, null when it is another site's.
 */
function target(pageAddress, url) {
  let parsed
  try {
    // a link is read from the page itself: a bare "#anchor" is a place on it
    parsed = new URL(url, `https://site${pageAddress}`)
  } catch {
    return ['unreadable', '']
  }
  if (parsed.origin !== 'https://site' && parsed.origin !== siteOrigin) return [null, '']
  const path = parsed.pathname
  if (!(path === prefix + '/' || path.startsWith(prefix + '/'))) return ['outside', '']
  return [fileFor(path.slice(prefix.length + 1)), decodeURIComponent(parsed.hash.slice(1))]
}

const text = new Map()
const read = path => {
  if (!text.has(path)) text.set(path, existsSync(path) ? readFileSync(path, 'utf8') : '')
  return text.get(path)
}
const ids = path => new Set([...read(path).matchAll(/ id="([^"]*)"/g)].map(m => m[1]))

const pages = files(dist).filter(path => path.endsWith('.html'))
const addresses = new Set(pages.map(addressOf))
const problems = []

for (const page of pages) {
  const address = addressOf(page)
  const html = read(page)
  const zh = address.startsWith(`${prefix}/zh-CN/`)
  // the page for an address that leads nowhere, in either language
  const missing = /\/404$/.test(address)

  const h1 = html.match(/<h1[\s>]/g)?.length ?? 0
  if (!missing && h1 !== 1) problems.push(`${address} has ${h1} titles of its own (<h1>)`)
  const lang = /<html[^>]*\blang="([^"]*)"/.exec(html)?.[1]
  if (lang !== (zh ? 'zh-CN' : 'en-US')) problems.push(`${address}: the page says it is in ${lang}`)
  if (!missing && !/<link rel="canonical" href="/.test(html)) problems.push(`${address}: no canonical address`)
  // the one line of a page, for the preview of a link to it and for a search
  if (!/<meta name="description" content="[^"]+"/.test(html)) {
    problems.push(`${address}: no description in its front matter, so a link to it has no line to show`)
  }

  for (const tag of html.matchAll(/<(a|link|img|script|source|iframe|video|audio)\b([^>]*)>/g)) {
    const attribute = /\b(?:href|src)="([^"]*)"/.exec(tag[2])
    if (!attribute) continue
    const url = attribute[1].replaceAll('&amp;', '&')
    if (/^(mailto:|javascript:|data:)/.test(url)) continue
    const [file, anchor] = target(address, url)
    const where = `${address} → ${url}`
    if (file === 'outside') {
      problems.push(`${where} — no ${base} in it, so it is nowhere once the site is published`)
    } else if (file === 'unreadable') {
      problems.push(`${where} — not an address`)
    } else if (!file) {
      continue
    } else if (!existsSync(file)) {
      problems.push(`${where} — nothing is built there`)
    } else if (anchor && !ids(file).has(anchor)) {
      problems.push(`${where} — no such place on that page`)
    }
  }

  // the addresses a page writes for a crawler rather than for a reader: its
  // own, and the picture of its preview on a card
  for (const tag of html.matchAll(/<meta\b[^>]*>/g)) {
    const key = /\b(?:property|name)="([^"]*)"/.exec(tag[0])?.[1]
    if (!['og:url', 'og:image', 'twitter:image'].includes(key)) continue
    const url = /\bcontent="([^"]*)"/.exec(tag[0])?.[1].replaceAll('&amp;', '&')
    const [file, anchor] = target(address, url ?? '')
    const where = `${address} → ${url}`
    if (file === 'outside') {
      problems.push(`${where} — no ${base} in it, so it is nowhere once the site is published`)
    } else if (file === 'unreadable') {
      problems.push(`${where} — not an address`)
    } else if (!file) {
      problems.push(`${where} — another site's`)
    } else if (!existsSync(file)) {
      problems.push(`${where} — nothing is built there`)
    } else if (anchor) {
      problems.push(`${where} — a place on the page is no address for a crawler`)
    }
  }
}

// Every page says what it is in one line: a `description` in its front
// matter, for the preview of a link to it and for a line of a search result.
// The built page does not show whether it has one — the site's own line is
// put there when a page has none — so this reads the sources.
for (const path of sources()) {
  const rel = relative(join(here, '..'), path).split(sep).join('/')
  const text = read(path)
  const end = text.startsWith('---\n') ? text.indexOf('\n---\n', 4) : -1
  if (end < 0 || !/^description: .+$/m.test(text.slice(0, end))) {
    problems.push(`${rel}: no description in its front matter`)
  }
}

// A page in one language has its twin in the other — a rule of these pages,
// and one that a page added in a hurry breaks.
const chinese = `${prefix}/zh-CN`
for (const address of addresses) {
  if (address === `${prefix}/`) continue
  const twin = address.startsWith(`${chinese}/`) ? prefix + address.slice(chinese.length) : chinese + address.slice(prefix.length)
  if (!addresses.has(twin)) problems.push(`${address}: there is no page in the other language`)
}

const sitemap = join(dist, 'sitemap.xml')
if (!existsSync(sitemap)) {
  problems.push('no sitemap.xml in the build')
} else {
  const listed = new Set([...read(sitemap).matchAll(/<loc>([^<]+)<\/loc>/g)].map(m => m[1]))
  const origin = new URL([...listed][0]).origin
  for (const address of addresses) {
    const missing = /\/404$/.test(address)
    const there = listed.has(origin + address)
    // a page that says a thing is nowhere is no place to send a crawler
    if (missing && there) problems.push(`${address} is in the sitemap`)
    if (!missing && !there) problems.push(`${address} is not in the sitemap`)
  }
}

console.log(`check-links: ${pages.length} pages, ${problems.length} problems`)
for (const problem of problems) console.error(`  ${problem}`)
process.exit(problems.length ? 1 : 0)
