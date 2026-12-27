import test from 'node:test'
import assert from 'node:assert/strict'
import { importEvents, importByteLimit } from '../src/utils/importStream.ts'

const progress = {
  type: 'progress',
  word: '日本語',
  current: 1,
  success: true,
  success_count: 1,
  error_count: 0,
}
const finish = {
  type: 'complete',
  client_id: 'fixture',
  success: true,
  total_processed: 1,
  success_count: 1,
  error_count: 0,
}
function parse(text, split = false) {
  const bytes = new TextEncoder().encode(text)
  const body = new ReadableStream({
    start(controller) {
      if (split) for (const byte of bytes) controller.enqueue(Uint8Array.of(byte))
      else controller.enqueue(bytes)
      controller.close()
    },
  })
  return Array.fromAsync(importEvents(body))
}
test('SSE events survive split UTF-8, split CRLF, comments and coalesced reads', async () => {
  const data = [progress, finish, progress]
    .map((x) => 'data: ' + JSON.stringify(x) + '\r\n\r\n')
    .join('')
  for (const split of [true, false])
    assert.deepEqual(await parse(':keepalive\n\n' + data, split), [progress, finish])
})
test('truncated and contradictory messages cannot signal success', async () => {
  assert.deepEqual(await parse('data: ' + JSON.stringify(finish)), [])
  await assert.rejects(parse('data: ' + JSON.stringify({ ...finish, error_count: 1 }) + '\n'))
  await assert.rejects(parse('data: {broken}\n'))
  await assert.rejects(parse('data: ' + 'x'.repeat(importByteLimit)))
})
test('failed imports distinguish cancellation and discard diagnostics', async () => {
  for (const error of ['cancelled', 'fixture-detail'])
    assert.deepEqual(await parse('data: ' + JSON.stringify({ type: 'error', error }) + '\n'), [
      { type: 'error', error: error === 'cancelled' ? 'cancelled' : 'failed' },
    ])
})
