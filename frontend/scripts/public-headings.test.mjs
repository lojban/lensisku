import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

for (const [component, title] of [
  ['pages/ThreadView', 'pageTitle'],
  ['pages/MessageDetail', 'pageTitle'],
  ['pages/LingoCourses', 'catalogTitle'],
  ['components/LingoUnitBanner', 'title'],
]) {
  test(`${component} exposes its localized or data-driven title as a primary heading`, () => {
    const source = readFileSync(new URL(`../src/${component}.vue`, import.meta.url), 'utf8')
    const headings = [...source.matchAll(/<h1\b[^>]*>([\s\S]*?)<\/h1>/g)]
    assert.equal(headings.length, 1)
    assert.ok(headings[0][1].includes(title))
  })
}
