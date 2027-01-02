import assert from 'node:assert/strict'
import test from 'node:test'
import {
  freeDiscussionSubject,
  discussionProps,
  hasThreadScope,
  waveRootQuery,
} from '../src/utils/discussion.ts'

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

test('wave root is hidden at the root and preserves the thread on reply-only links', () => {
  const root = { thread_id: 23, parent_id: null }
  const reply = { thread_id: 23, parent_id: 6 }
  const query = { comment_id: '7', scroll_to: '7', reply_to: '7', valsi_id: '4' }
  assert.equal(waveRootQuery(query, root, 1), undefined)
  assert.equal(waveRootQuery(query, undefined, 1), undefined)
  assert.deepEqual(waveRootQuery(query, reply, 1), { thread_id: '23', valsi_id: '4' })
  assert.deepEqual(waveRootQuery({ comment_id: '7' }, reply, 1), { thread_id: '23' })
})

test('free discussion headers use the opening subject even on a later page', () => {
  const comments = [{ parent_id: 1, subject: 'Reply' }]
  assert.equal(freeDiscussionSubject({ comments, free_discussion_subject: 'Topic' }), 'Topic')
  assert.equal(freeDiscussionSubject({ comments, free_discussion_subject: '' }), '')
  assert.equal(freeDiscussionSubject({ comments }), null)
})

test('linked discussions do not get a free discussion label', () => {
  const root = { parent_id: null, subject: 'Topic' }
  assert.equal(freeDiscussionSubject({ comments: [root], free_discussion_subject: null }), null)
  for (const key of ['valsi_id', 'definition_id', 'definition_link_id', 'collection_id']) {
    assert.equal(freeDiscussionSubject({ comments: [{ ...root, [key]: 1 }] }), null)
  }
  assert.equal(freeDiscussionSubject({ comments: [root] }), 'Topic')
})
