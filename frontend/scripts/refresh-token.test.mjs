import assert from 'node:assert/strict'
import test from 'node:test'
import { readRefreshToken, storeRefreshToken } from '../src/utils/refreshToken.ts'

function fixture() {
  const entries = new Map()
  return {
    getItem: (key) => entries.get(key) ?? null,
    setItem: (key, value) => entries.set(key, String(value)),
    removeItem: (key) => entries.delete(key),
  }
}

test('access-only signup clears any previous refresh token', () => {
  const storage = fixture()
  storeRefreshToken(storage, 'test-only')
  assert.equal(readRefreshToken(storage), 'test-only')
  storeRefreshToken(storage, undefined)
  assert.equal(readRefreshToken(storage), '')
  assert.equal(storage.getItem('refreshToken'), null)
})

test('old signup placeholders are never sent to the refresh API', () => {
  const storage = fixture()
  for (const value of [undefined, null]) {
    storage.setItem('refreshToken', value)
    assert.equal(readRefreshToken(storage), '')
    assert.equal(storage.getItem('refreshToken'), null)
  }
})
