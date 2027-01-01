import assert from 'node:assert/strict'
import test from 'node:test'
import { effectScope, nextTick, ref } from 'vue'
import { useButtonTheme, useDocumentButtonTheme } from '../src/composables/useButtonTheme.ts'

test('Lingo temporarily overrides both dictionary themes, including teleported controls', async (t) => {
  const scope = effectScope()
  const dataset = {}
  globalThis.document = { documentElement: { dataset } }
  t.after(() => {
    scope.stop()
    delete globalThis.document
  })
  const lingo = ref(false)
  scope.run(() => useDocumentButtonTheme(() => lingo.value))
  const { buttonTheme, setButtonTheme } = useButtonTheme()
  for (const preference of ['aqua', 'flat']) {
    setButtonTheme(preference)
    await nextTick()
    assert.equal(dataset.buttonTheme, preference)
    lingo.value = true
    await nextTick()
    assert.equal(dataset.buttonTheme, 'lingo')
    assert.equal(buttonTheme.value, preference)
    lingo.value = false
    await nextTick()
    assert.equal(dataset.buttonTheme, preference)
  }
})
