import assert from 'node:assert/strict'
import test from 'node:test'
import { loadMathJax, typesetMath } from '../src/utils/mathJax.ts'

test('previews wait for the math script and skip rows removed during loading', async (t) => {
  let script
  globalThis.document = {
    createElement: () => ({}),
    head: {
      appendChild: (el) => {
        script = el
      },
    },
  }
  globalThis.window = { MathJax: {} }
  t.after(() => {
    delete globalThis.window
    delete globalThis.document
  })
  loadMathJax()
  const removed = { isConnected: true }
  const visible = { isConnected: true }
  const rendered = []
  const first = typesetMath(removed)
  const second = typesetMath(visible)
  await Promise.resolve()
  removed.isConnected = false
  window.MathJax.typesetPromise = async (nodes) => rendered.push(...nodes)
  script.onload()
  await Promise.all([first, second])
  assert.deepEqual(rendered, [visible])
  loadMathJax()
  window.MathJax = {}
  script.onerror()
  await typesetMath(visible)
})
