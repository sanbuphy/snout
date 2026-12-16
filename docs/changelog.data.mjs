// The repository's changelog, rendered for the site. The changelog has one
// home — CHANGELOG.md, in the root, where a release's notes come from — and
// this reads it when the site is built, so the two cannot drift apart.
import { readFileSync } from 'node:fs'
import { createMarkdownRenderer } from 'vitepress'

const file = new URL('../CHANGELOG.md', import.meta.url)
const here = new URL('.', import.meta.url).pathname

export default {
  async load() {
    const md = await createMarkdownRenderer(here, {}, '/')
    const text = readFileSync(file, 'utf8')
    // the page has a title of its own
    return md.render(text.replace(/^# .*\n/, ''))
  },
}
