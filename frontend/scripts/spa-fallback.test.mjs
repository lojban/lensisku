import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { supportedLocales } from '../src/config/locales.ts'

const config = readFileSync(new URL('../../nginx.conf', import.meta.url), 'utf8')
const router = readFileSync(new URL('../src/router/index.ts', import.meta.url), 'utf8')
const paths = [...router.matchAll(/\bpath: '([^']*)'/g)]
  .map(([, path]) => path)
  .filter((path) => !path.includes(':pathMatch') && path !== '/' && !path.startsWith('/oauth/'))
const rules = [...config.matchAll(/rewrite \(\?i\)(\S+) \/index\.html last;/g)].map(
  ([, pattern]) => new RegExp(pattern, 'i')
)
const accepts = (path) => rules.some((rule) => rule.test(path))

test('SPA fallback preserves every Vue route with and without a locale', () => {
  assert.ok(paths.length >= 69)
  assert.ok(accepts('/oauth/github'))
  for (const prefix of ['', ...supportedLocales.map((locale) => '/' + locale)]) {
    for (const path of [...paths, '/valsi/klama', '/wiki/sub/page/edit']) {
      const url = prefix + path.replace(/:[\w]+(?:\(\.\*\)|\?)?/g, 'sample')
      if (!url) continue
      assert.ok(accepts(url), url)
      assert.ok(accepts(url + '/'), url + '/')
    }
  }
})

test('unknown paths keep the error status when rendering the application shell', () => {
  assert.match(config, /try_files \$uri \$uri\.html \$uri\/ @spa;/)
  assert.match(config, /location @spa \{[^}]*error_page 404 \/index\.html;[^}]*return 404;/)
  for (const path of [
    '/en/missing-page',
    '/ru/collections/11/missing',
    '/jbo/unknown/nested',
    '/ja/login/extra',
    '/zh/oauth/github',
    '/dummy',
  ]) {
    assert.equal(accepts(path), false, path)
  }
})

test('dictionary and article links reach the metadata handler, editors stay in Vue', () => {
  const block = config.match(
    /location ~ (\S+valsi\S+) \{\s+([^}]*proxy_pass http:\/\/127\.0\.0\.1:8080;)/
  )
  assert.ok(block)
  const dynamic = new RegExp(block[1])
  for (const locale of supportedLocales) {
    for (const suffix of ['', '/']) {
      const base = '/' + locale + '/'
      for (const page of [
        'valsi/klama',
        'valsi/jbo/klama',
        'valsi/art-guaspi/example',
        'valsi/jbo/add',
        'wiki/id/12',
        'wiki/part/title',
        'message/12',
        'thread/subject',
      ]) {
        assert.ok(dynamic.test(base + page + suffix), page)
      }
      for (const page of ['valsi/add', 'wiki/add', 'wiki/part/title/edit', 'valsi/a/b/c']) {
        assert.equal(dynamic.test(base + page + suffix), false, page)
      }
    }
  }
  assert.ok(block[2].includes('rewrite ^(.+)/$ $1 break;'))
})

test('robots and root sitemap paths point at the dictionary sitemap handler', () => {
  const robots = readFileSync(new URL('../public/robots.txt', import.meta.url), 'utf8')
  assert.ok(robots.includes('Sitemap: https://lensisku.lojban.org/sitemap.xml'))
  const routes = [...config.matchAll(/location ~ (\S+) \{([^}]+)\}/g)]
  const sitemap = routes.find(([, pattern]) => new RegExp(pattern).test('/sitemap.xml'))
  assert.ok(sitemap)
  const pattern = new RegExp(sitemap[1])
  assert.ok(pattern.test('/sitemap-0.xml'))
  assert.ok(pattern.test('/sitemap-123.xml'))
  assert.ok(!pattern.test('/sitemap-extra.xml'))
  assert.ok(sitemap[2].includes('rewrite ^ /jbovlaste$uri break;'))
})
