import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

test('browser search discovery points to a working dictionary URL template', () => {
  const html = readFileSync(new URL('../index.html', import.meta.url), 'utf8')
  const link = html.match(/<link\b[^>]*\brel="search"[^>]*>/)?.[0]
  assert.ok(link)
  assert.match(link, /type="application\/opensearchdescription\+xml"/)
  assert.match(link, /href="\/opensearch\.xml"/)
  const xml = readFileSync(new URL('../public/opensearch.xml', import.meta.url), 'utf8')
  const template = xml.match(/<Url\b[^>]*template="([^"]+)"/)?.[1]
  assert.ok(template)
  const term = 'blanu & crino'
  const url = new URL(
    template.replaceAll('&amp;', '&').replace('{searchTerms}', encodeURIComponent(term))
  )
  assert.equal(url.origin, 'https://lensisku.lojban.org')
  assert.equal(url.searchParams.get('mode'), 'dictionary')
  assert.equal(url.searchParams.get('q'), term)
})
