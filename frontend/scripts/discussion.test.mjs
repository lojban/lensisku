import assert from 'node:assert/strict'
import test from 'node:test'
import { discussionProps, hasThreadScope } from '../src/utils/discussion.ts'

test('thread links preserve the thread and scroll target independently', () => {
  const props = discussionProps({ query: { thread_id: '123', scroll_to: '456' } })
  assert.equal(props.threadId, 123)
  assert.equal(props.scrollTo, 456)
  assert.equal(hasThreadScope(props), true)
})

test('empty links and scroll targets alone never start thread requests', () => {
  for (const thread_id of [undefined, null, '', '0', '-1', '123x', '2147483648', ['1', '2']]) {
    const props = discussionProps({ query: { thread_id, scroll_to: '456' } })
    assert.equal(hasThreadScope(props), false)
  }
})

test('all supported discussion contexts can load comments', () => {
  for (const key of [
    'valsi_id',
    'definition_id',
    'natlang_word_id',
    'collection_id',
    'comment_id',
  ]) {
    assert.equal(hasThreadScope(discussionProps({ query: { [key]: '1' } })), true)
  }
})
