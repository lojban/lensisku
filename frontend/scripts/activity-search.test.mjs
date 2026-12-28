import test from 'node:test'
import assert from 'node:assert/strict'
import { activityResultQuery, activitySearchTabQuery } from '../src/utils/routeQuery.ts'

const search = {
  feed: 'search',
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

for (const scope of ['dictionary', 'discussions', 'wiki', 'mail']) {
  test(`clicking the ${scope} count opens ranked Activity without stale controls`, () => {
    const target = activityResultQuery(scope, search.q, true, search, [2])
    assert.deepEqual(target, {
      q: search.q,
      semantic: 'true',
      wave_source: scope === 'dictionary' ? 'definitions' : scope,
      sort_by: 'relevance',
      ...(scope === 'dictionary' ? { langs: '2', word_type: '1' } : {}),
    })
    assert.deepEqual(activitySearchTabQuery(target, search), search)
  })
}

test('returning to Search after reload honors explicit selection even with no dictionary hits', () => {
  const activity = { q: 'blanu', wave_source: 'wiki', semantic: 'true' }
  assert.deepEqual(activitySearchTabQuery(activity, {}), {
    feed: 'search',
    q: 'blanu',
    scope: 'dictionary',
    mode: 'semantic',
  })
})
