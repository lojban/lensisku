import assert from 'node:assert/strict'
import test from 'node:test'
import { matchesSearchShortcut, readShortcut } from '../src/utils/searchShortcut.ts'

const key = (key, overrides = {}) => ({
  key,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  altKey: false,
  ...overrides,
})

test('default, corrupt and future preferences leave shortcuts alone', () => {
  for (const raw of [null, '{', 'null', '{"version":2,"mode":"s","letter":"s"}']) {
    assert.equal(readShortcut(raw).mode, 'off')
  }
})

test('only the exact enabled shortcut matches', () => {
  for (const mode of ['off', 's', '/', 'custom', 'primary']) {
    for (const modifiers of [{ ctrlKey: true }, { metaKey: true }]) {
      assert.equal(matchesSearchShortcut(key('f', modifiers), mode, 'f', true), false)
      assert.equal(matchesSearchShortcut(key('/', modifiers), mode, 's', false), false)
    }
  }
  for (const flag of ['repeat', 'defaultPrevented', 'isComposing', 'altKey', 'shiftKey']) {
    assert.equal(matchesSearchShortcut(key('s', { [flag]: true }), 's', 's', false), false)
  }
  assert.ok(matchesSearchShortcut(key('/'), '/', 's', false))
  assert.ok(matchesSearchShortcut(key('s'), 's', 's', true))
  assert.ok(matchesSearchShortcut(key('k', { metaKey: true }), 'primary', 's', true))
  assert.ok(
    matchesSearchShortcut(key('J', { ctrlKey: true, shiftKey: true }), 'custom', 'j', false)
  )
})

test('the primary shortcut follows the platform and never activates by default', () => {
  for (const mac of [true, false]) {
    const event = key('k', { metaKey: mac, ctrlKey: !mac })
    assert.ok(matchesSearchShortcut(event, 'primary', 's', mac))
    assert.equal(matchesSearchShortcut(event, 'primary', 's', !mac), false)
    assert.equal(matchesSearchShortcut(event, 'off', 's', mac), false)
  }
})
