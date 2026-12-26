import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { noindexRoutes } from '../src/config/routeSeo.ts'

const read = (path) => readFileSync(new URL('../src/' + path, import.meta.url), 'utf8')
const routes = read('router/index.ts').split('const baseRoutes:')[1].split('const localeRoutes')[0]
const publicPages = routes
  .split('\n  {')
  .filter((entry) => /\bcomponent:/.test(entry))
  .map((entry) => entry.match(/\bname: '([^']+)'/)?.[1])
  .filter((name) => !noindexRoutes.has(name))

for (const locale of ['en', 'ja', 'jbo', 'ru', 'zh']) {
  test(`${locale} provides distinct search metadata for each public page before hydration`, () => {
    assert.ok(publicPages.includes('Activity') && publicPages.includes('Create'))
    const { seo } = JSON.parse(read(`locales/${locale}.json`))
    for (const fields of [seo.publicTitles, seo.publicDescriptions]) {
      const seen = new Set()
      for (const name of publicPages) {
        const value = fields[name]?.trim()
        assert.ok(value, `Missing public metadata for ${name}`)
        assert.ok(!seen.has(value), `Duplicate public metadata for ${name}`)
        seen.add(value)
      }
    }
  })
}
