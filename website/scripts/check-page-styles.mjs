// Check each standalone HTML response with only the CSS that a direct visitor receives.
import assert from 'node:assert/strict'
import { readdir, readFile } from 'node:fs/promises'
import { join } from 'node:path'

const root = '.output/public'
const pages = (await readdir(root, { recursive: true })).filter(file => file.endsWith('.html'))
assert.ok(pages.length, 'Expected prerendered HTML pages')
const stylesheets = new Map()
for (const page of pages) {
  const html = await readFile(join(root, page), 'utf8')
  const body = html.match(/<body\b[^>]*\bclass="([^"]+)"/)?.[1]
  assert.ok(body, `Missing styled body in ${page}`)
  const linkedStyles = []
  for (const [tag] of html.matchAll(/<link\b[^>]*>/g)) {
    if (!tag.includes('rel="stylesheet"')) continue
    const href = tag.match(/\bhref="([^"]+)"/)?.[1]
    assert.ok(href?.startsWith('/'), `Missing local stylesheet URL in ${page}`)
    if (!stylesheets.has(href)) stylesheets.set(href, await readFile(join(root, href), 'utf8'))
    linkedStyles.push(stylesheets.get(href))
  }
  const css = linkedStyles.join('\n')
  for (const name of body.split(/\s+/)) {
    assert.ok(css.includes(`.${name}`), `${page} loads no stylesheet defining body class ${name}`)
  }
}
console.log(`Verified standalone stylesheets for ${pages.length} HTML pages.`)
