import test from 'node:test'
import assert from 'node:assert/strict'
import { activityResultQuery, topbarSearchState } from '../src/utils/routeQuery.ts'

const search = {
  q: 'blanu',
  mode: 'semantic',
  page: '3',
  scope: 'dictionary',
  langs: '2',
  word_type: '1',
  sort_order: 'asc',
  group_by_thread: 'true',
  from: '2025-01-01',
}

for (const scope of ['discussions', 'wiki', 'mail', 'comments', 'jbotcan', 'freeforums']) {
  test(`the ${scope} shortcut keeps the term and resets pagination`, () => {
    assert.deepEqual(activityResultQuery(scope, search.q, true), {
      q: search.q,
      semantic: 'true',
      wave_source: scope,
      sort_by: 'relevance',
    })
    assert.deepEqual(activityResultQuery(scope, '', false), { wave_source: scope })
  })
}

test('thread grouping follows all discussion sources and stops at Wiki or Dictionary', () => {
  for (const scope of ['discussions', 'mail', 'comments', 'freeforums', 'jbotcan']) {
    const next = activityResultQuery(scope, search.q, false, search)
    assert.equal(next.group_by_thread, 'true')
    assert.equal(next.page, undefined)
    assert.equal(next.q, search.q)
    assert.equal(next.from, search.from)
  }
  for (const scope of ['dictionary', 'wiki'])
    assert.equal(activityResultQuery(scope, search.q, false, search).group_by_thread, undefined)
})

test('Dictionary distinguishes empty browsing from the logo feed', () => {
  assert.deepEqual(activityResultQuery('dictionary', '', false), {
    mode: 'dictionary',
    scope: 'dictionary',
  })
  assert.deepEqual(activityResultQuery('dictionary', 'coi', true, search), {
    q: 'coi',
    mode: 'semantic',
  })
})
test('switching activity sources preserves dates and compatible sorting', () => {
  assert.deepEqual(activityResultQuery('wiki', 'coi', false, { ...search, sort_by: 'oldest' }), {
    q: 'coi',
    wave_source: 'wiki',
    from: search.from,
    sort_by: 'oldest',
  })
})

test('switching from discussions opens a ranked source for the same term', () => {
  assert.deepEqual(activityResultQuery('wiki', 'coi', false, { q: 'coi' }), {
    q: 'coi',
    wave_source: 'wiki',
    sort_by: 'relevance',
  })
})

test('the shared field reads only the current search surface', () => {
  const state = (path, params = search) => topbarSearchState('/en', path, params)
  assert.deepEqual(state('/en/'), {
    submitOnly: false,
    activity: false,
    query: 'blanu',
    mode: 'dictionary',
  })
  assert.deepEqual(state('/en/activity'), {
    submitOnly: false,
    activity: true,
    query: 'blanu',
    mode: 'dictionary',
  })
  assert.equal(state('/en/activity/', { q: 'x'.repeat(300) }).query.length, 256)
  for (const feed of ['events', 'news']) {
    const eventSearch = state('/en/activity', { ...search, feed })
    assert.equal(eventSearch.query, '')
    assert.equal(eventSearch.submitOnly, true)
    assert.equal(eventSearch.activity, false)
  }
  assert.equal(state('/en/library').query, '')
  assert.equal(state('/en/library').submitOnly, true)
  assert.equal(state('/en', { mode: 'messages' }).mode, 'comments')
})
