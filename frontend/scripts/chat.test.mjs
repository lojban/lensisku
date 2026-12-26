import assert from 'node:assert/strict'
import test from 'node:test'
import { mergeMessages, submitsMessage } from '../src/utils/chat.ts'
test('live echoes replace history and late sends stay in their thread', () => {
  const first = { thread_id: 1, message_id: 1 }
  const next = { thread_id: 1, message_id: 2 }
  const echo = { ...next, is_from_sender: true }
  assert.deepEqual(mergeMessages(1, [next, first], [echo, { ...first, thread_id: 2 }]), [
    first,
    echo,
  ])
})
test('composition and line breaks do not send messages', () => {
  const enter = { key: 'Enter' }
  assert.equal(submitsMessage(enter), true)
  for (const modifier of [
    { shiftKey: true },
    { isComposing: true },
    { keyCode: 229 },
    { key: 'a' },
  ])
    assert.equal(submitsMessage({ ...enter, ...modifier }), false)
})
