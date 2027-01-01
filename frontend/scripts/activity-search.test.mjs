import test from 'node:test'
import assert from 'node:assert/strict'
import {
  activityResultQuery,
  combinedFiltersFromQuery,
  combinedFiltersToQuery,
  commitHomeQuery,
  restorableHomeQuery,
  sourceView,
  parseSourceView,
  topbarSearchState,
} from '../src/utils/routeQuery.ts'

const search = {
  q: 'blanu',
  mode: 'dictionary',
  semantic: 'true',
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

test('Dictionary distinguishes empty browsing from the default feed', () => {
  assert.deepEqual(activityResultQuery('dictionary', '', false), {
    mode: 'dictionary',
    semantic: 'true',
    scope: 'dictionary',
  })
  assert.deepEqual(activityResultQuery('dictionary', 'coi', true, search), {
    q: 'coi',
    mode: 'dictionary',
    semantic: 'true',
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

test('Dictionary restores saved filters without reviving a previous search or activity state', (t) => {
  const values = new Map()
  const storage = {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => values.set(key, value),
  }
  for (const [key, value] of Object.entries({
    window: {},
    localStorage: storage,
    sessionStorage: storage,
  })) {
    const original = Object.getOwnPropertyDescriptor(globalThis, key)
    Object.defineProperty(globalThis, key, { configurable: true, value })
    t.after(() => {
      if (original) Object.defineProperty(globalThis, key, original)
      else delete globalThis[key]
    })
  }
  assert.equal(activityResultQuery('dictionary', '', false).semantic, 'true')
  values.set('selectedCollections', '[100]')
  const filters = {
    langs: '2,1',
    collections: '12',
    popular_collections: '0',
    word_type: '3',
    isExpanded: 'true',
  }
  commitHomeQuery({
    ...filters,
    mode: 'dictionary',
    semantic: 'false',
    q: 'old',
    definition_id: '9',
    page: '4',
    group_by_thread: 'true',
    wave_source: 'mail',
  })
  for (const source of [undefined, { wave_source: 'wiki' }, search]) {
    assert.deepEqual(activityResultQuery('dictionary', '', false, source), {
      ...filters,
      mode: 'dictionary',
      semantic: 'false',
      scope: 'dictionary',
    })
  }
  assert.deepEqual(activityResultQuery('dictionary', 'coi', false), {
    ...filters,
    mode: 'dictionary',
    semantic: 'false',
    q: 'coi',
  })
  const explicit = restorableHomeQuery({ mode: 'dictionary', semantic: 'true', langs: '5' })
  assert.equal(explicit.semantic, 'true')
  assert.equal(explicit.langs, '5')
  commitHomeQuery({ mode: 'dictionary', langs: '1' })
  assert.deepEqual(activityResultQuery('dictionary', '', false), {
    mode: 'dictionary',
    semantic: 'true',
    scope: 'dictionary',
    langs: '1',
  })
  assert.equal(activityResultQuery('dictionary', 'coi', true).mode, 'dictionary')
})

test('By meaning defaults on and round-trips independently of Dictionary mode', () => {
  const defaults = combinedFiltersFromQuery({ mode: 'dictionary' })
  assert.equal(defaults.isSemantic, true)
  for (const isSemantic of [false, true]) {
    const query = combinedFiltersToQuery({ ...defaults, isSemantic })
    assert.equal(query.semantic, String(isSemantic))
    assert.equal(combinedFiltersFromQuery({ ...query, mode: 'dictionary' }).isSemantic, isSemantic)
  }
})

test('logo remembers the exact source view, including empty Dictionary and both News modes', () => {
  for (const [path, query] of [
    ['/en/', { mode: 'dictionary', scope: 'dictionary', langs: '2,1', popular_collections: '0' }],
    ['/en', { ...search, semantic: 'false', expand_ci: '8' }],
    ['/en', {}],
    ['/en/activity', { feed: 'news' }],
    ['/en/activity', { feed: 'events' }],
    [
      '/en/activity',
      {
        wave_source: 'mail',
        group_by_thread: 'true',
        page: '4',
        sort_by: 'oldest',
        from: '2026-01-01',
        until: '2026-01-31',
      },
    ],
    ['/en/activity', { wave_source: 'wiki', q: 'coi', semantic: 'true', sort_by: 'relevance' }],
  ]) {
    const view = sourceView('/en', path, { ...query, unrelated: 'ignored' })
    assert.deepEqual(parseSourceView(JSON.stringify(view)), {
      version: 1,
      activity: path === '/en/activity',
      query,
    })
  }
  assert.equal(sourceView('/en', '/en/valsi/jbo/abu', { langid: '2' }), null)
  assert.equal(sourceView('/en', '/en/activity/details', {}), null)
})

test('logo ignores malformed storage and cannot restore arbitrary destinations', () => {
  for (const raw of [null, 'bad', '{}', '{"version":2,"activity":true,"query":{}}'])
    assert.equal(parseSourceView(raw), null)
  assert.deepEqual(
    parseSourceView(
      JSON.stringify({
        version: 1,
        activity: true,
        path: '/other',
        query: { wave_source: 'wiki', q: {}, stray: 'ignored' },
      })
    ),
    { version: 1, activity: true, query: { wave_source: 'wiki' } }
  )
})
