import assert from 'node:assert/strict'
import { mkdtempSync, renameSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
import { configChanged } from './config-changes.mjs'

test('only new config contents trigger a restart, including atomic saves', (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'vite-config-'))
  t.after(() => rmSync(dir, { recursive: true, force: true }))
  const file = join(dir, 'tailwind.lingo.mjs')
  writeFileSync(file, 'a')
  const changed = configChanged(file)
  assert.equal(changed(), false)
  writeFileSync(file, 'a')
  assert.equal(changed(), false)
  writeFileSync(file, 'b')
  assert.equal(changed(), true)
  assert.equal(changed(), false)
  writeFileSync(file + '.tmp', 'c')
  renameSync(file + '.tmp', file)
  assert.equal(changed(), true)
  rmSync(file)
  assert.equal(changed(), true)
  assert.equal(changed(), false)
  writeFileSync(file, 'c')
  assert.equal(changed(), true)
})
