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
