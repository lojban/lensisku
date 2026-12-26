import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { supportedLocales } from '../src/config/locales.ts'

const article = readFileSync(new URL('../src/pages/WikiArticle.vue', import.meta.url), 'utf8')

test('the full Wiki article renders on mount and retains hash navigation', () => {
  const component = article.match(/<WikiContent\b[^>]*\/>/)?.[0]
  assert.ok(component?.includes(':content="article.markdown"'))
  assert.ok(component.includes('@rendered="scrollToHash"'))
  assert.ok(/\seager\s/.test(component))
})

test('Wiki fallback metadata uses the article catalog in every supported locale', () => {
  for (const section of ['publicTitles', 'publicDescriptions']) {
    assert.ok(article.includes(`t('seo.${section}.WikiArticle')`))
    for (const locale of supportedLocales) {
      const file = new URL(`../src/locales/${locale}.json`, import.meta.url)
      assert.ok(JSON.parse(readFileSync(file, 'utf8')).seo[section].WikiArticle.trim())
    }
  }
})
