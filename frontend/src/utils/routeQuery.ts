import type { LocationQuery } from 'vue-router'

/** First string from a vue-router query value (may be `string[]`). */
export function queryStr(v: string | string[] | null | undefined): string {
  if (v == null) return ''
  return Array.isArray(v) ? (v[0] ?? '') : v
}

/** First segment from a route param (may be `string[]`). */
export function paramStr(v: string | string[] | null | undefined): string {
  return queryStr(v)
}

/** CombinedFilters fields that are mirrored in the URL. */
export type CombinedFiltersUrlState = {
  selectedLanguages: number[]
  selectedCollections: number[]
  usernames: string[]
  excludeUsernames: string[]
  selmaho: string
  word_type: number[]
  source_langid: number
  searchInPhrases: boolean
  includePopularCollections: boolean
  isSemantic: boolean
  isExpanded: boolean
}

const HOME_SEARCH_MODES = new Set(['dictionary', 'comments', 'messages'])

/** Dictionary preferences shared by Home and the source selector. */
const HOME_PRESERVED_QUERY_KEYS = [
  'q',
  'mode',
  'semantic',
  'langs',
  'collections',
  'selmaho',
  'username',
  'exclude_usernames',
  'word_type',
  'source_langid',
  'searchInPhrases',
  'popular_collections',
  'isExpanded',
  'group_by_thread',
  'wave_source',
  'sort_by',
  'sort_order',
  'definition_id',
] as const

const LAST_HOME_QUERY_KEY = 'lensisku:lastHomeQuery'

// Capture the current source view. Keep this separate from filter defaults
// so a new search never inherits a previous term, tab or page.
const SOURCE_VIEW_QUERY_KEYS = [
  ...HOME_PRESERVED_QUERY_KEYS,
  'scope',
  'page',
  'expand_ci',
  'feed',
  'source',
  'from',
  'until',
] as const

function sourceViewQuery(input: Record<string, unknown>): LocationQuery {
  const query: LocationQuery = {}
  for (const key of SOURCE_VIEW_QUERY_KEYS) {
    const value = input[key]
    if (typeof value === 'string') query[key] = value
    else if (Array.isArray(value) && value.every((item) => typeof item === 'string'))
      query[key] = value
  }
  return query
}

export function sourceView(home: string, path: string, query: LocationQuery) {
  const current = path.replace(/\/$/, '')
  const activity = current === home + '/activity'
  if (current !== home && !activity) return null
  return { version: 1, activity, query: sourceViewQuery(query) }
}

export function parseSourceView(raw: string | null): ReturnType<typeof sourceView> {
  if (!raw || raw.length > 32768) return null
  try {
    const value = JSON.parse(raw)
    if (
      value?.version !== 1 ||
      typeof value.activity !== 'boolean' ||
      !value.query ||
      typeof value.query !== 'object' ||
      Array.isArray(value.query)
    )
      return null
    return { version: 1, activity: value.activity, query: sourceViewQuery(value.query) }
  } catch {
    return null
  }
}

function splitCsv(value: string): string[] {
  return value
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean)
}

/** Valsi type ids from a query value, a single id, or an id list. */
export function parseWordTypeIds(value: unknown): number[] {
  if (Array.isArray(value)) {
    return value.map((part) => Number(part)).filter((id) => Number.isFinite(id))
  }
  if (typeof value === 'number' && Number.isFinite(value)) return [value]
  if (typeof value !== 'string' || !value.trim()) return []
  return value
    .split(',')
    .map((part) => Number(part.trim()))
    .filter((id) => Number.isFinite(id))
}

export function wordTypesToQueryParam(ids: number[] | null | undefined): string | undefined {
  const clean = parseWordTypeIds(ids)
  return clean.length ? clean.join(',') : undefined
}

function csvOrUndefined(values: Array<string | number> | undefined): string | undefined {
  if (!values?.length) return undefined
  return values.join(',')
}

function queryCsv(v: string | string[] | null | undefined): string {
  if (v == null) return ''
  if (Array.isArray(v)) {
    return v
      .flatMap((part) => String(part).split(','))
      .map((s) => s.trim())
      .filter(Boolean)
      .join(',')
  }
  return String(v)
}

/** Drop empty/undefined keys so vue-router actually removes them from the URL. */
export function compactQuery(query: Record<string, unknown>): Record<string, string> {
  const out: Record<string, string> = {}
  for (const [key, value] of Object.entries(query)) {
    if (value === undefined || value === null || value === '') continue
    if (Array.isArray(value)) {
      const joined = queryCsv(value as string[])
      if (!joined) continue
      out[key] = joined
      continue
    }
    const s = String(value)
    if (s === '' || s === 'undefined') continue
    out[key] = s
  }
  return out
}

export type EventMode = 'events' | 'news'

export function eventMode(query: LocationQuery): EventMode | undefined {
  return query.feed === 'events' || query.feed === 'news' ? query.feed : undefined
}

export function topbarSearchState(home: string, path: string, params: LocationQuery) {
  const current = path.replace(/\/$/, '')
  const activity = current === home + '/activity' && !eventMode(params)
  const onHome = current === home
  const query = queryStr(params.q)
  return {
    activity,
    submitOnly: !activity && !onHome,
    query: activity ? query.slice(0, 256) : onHome ? query : '',
    mode:
      onHome && (params.mode === 'comments' || params.mode === 'messages')
        ? 'comments'
        : 'dictionary',
  }
}

export type SearchSource =
  'dictionary' | 'discussions' | 'wiki' | 'mail' | 'comments' | 'jbotcan' | 'freeforums'

/** Source changes start on page one. Dictionary keeps the live term and restores its own filters. */
export function activityResultQuery(
  scope: SearchSource,
  term: string,
  semantic: boolean,
  activity?: LocationQuery,
  restorePreferences = true
) {
  if (scope === 'dictionary') {
    const saved = restorePreferences ? restorableHomeQuery({ scope: 'dictionary' }) : null
    return compactQuery({
      ...saved,
      q: term || undefined,
      scope: term ? undefined : 'dictionary',
      mode: 'dictionary',
      semantic: saved?.semantic ?? 'true',
    })
  }
  const sort = queryStr(activity?.sort_by)
  const browse = ['oldest', 'newest', 'title', 'reverse'].includes(sort)
  return compactQuery({
    q: term || undefined,
    wave_source: scope,
    group_by_thread: scope !== 'wiki' && activity?.group_by_thread === 'true' ? 'true' : undefined,
    semantic: term && semantic ? 'true' : undefined,
    sort_by: browse ? sort : term ? 'relevance' : undefined,
    from: activity?.from,
    until: activity?.until,
  })
}

export function combinedFiltersToQuery(
  filters: CombinedFiltersUrlState
): Record<string, string | undefined> {
  return {
    semantic: String(filters.isSemantic),
    langs: csvOrUndefined(filters.selectedLanguages),
    collections: csvOrUndefined(filters.selectedCollections),
    username: csvOrUndefined(filters.usernames),
    exclude_usernames: csvOrUndefined(filters.excludeUsernames),
    selmaho: filters.selmaho?.trim() || undefined,
    word_type: wordTypesToQueryParam(filters.word_type),
    source_langid:
      filters.source_langid && filters.source_langid !== 1
        ? String(filters.source_langid)
        : undefined,
    searchInPhrases: undefined,
    popular_collections: filters.includePopularCollections ? undefined : '0',
    isExpanded: filters.isExpanded ? 'true' : undefined,
  }
}

export function combinedFiltersFromQuery(query: LocationQuery): CombinedFiltersUrlState {
  const langs = queryCsv(query.langs)
  const collections = queryCsv(query.collections)
  const username = queryCsv(query.username)
  const exclude = queryCsv(query.exclude_usernames)
  const source = queryStr(query.source_langid)
  return {
    isSemantic: queryStr(query.semantic) !== 'false',
    selectedLanguages: langs
      ? langs
          .split(',')
          .map(Number)
          .filter((n) => Number.isFinite(n))
      : [],
    selectedCollections: collections
      ? collections
          .split(',')
          .map(Number)
          .filter((n) => Number.isFinite(n) && n > 0)
      : [],
    usernames: username ? splitCsv(username) : [],
    excludeUsernames: exclude ? splitCsv(exclude) : [],
    selmaho: queryStr(query.selmaho),
    word_type: parseWordTypeIds(queryCsv(query.word_type)),
    source_langid: source ? parseInt(source, 10) || 1 : 1,
    searchInPhrases: true,
    includePopularCollections: query.popular_collections !== '0',
    isExpanded: query.isExpanded === 'true',
  }
}

/** Filters that should list dictionary results even when the search box is empty. */
export function hasActiveSearchFilters(filters: CombinedFiltersUrlState): boolean {
  return Boolean(
    filters.selmaho?.trim() ||
    filters.usernames?.length ||
    filters.excludeUsernames?.length ||
    filters.word_type?.length ||
    filters.selectedCollections?.length ||
    (filters.source_langid && filters.source_langid !== 1)
  )
}

function pickHomeQuery(query: LocationQuery | Record<string, unknown>): Record<string, string> {
  const out: Record<string, string> = {}
  for (const key of HOME_PRESERVED_QUERY_KEYS) {
    const s = queryCsv(query[key] as string | string[] | null | undefined)
    if (!s) continue
    if (key === 'mode' && !HOME_SEARCH_MODES.has(s)) continue
    out[key] = s
  }
  return out
}

function parseStoredQueryRecord(raw: string | null): Record<string, string> {
  if (!raw) return {}
  try {
    const parsed = JSON.parse(raw) as unknown
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return {}
    return pickHomeQuery(parsed as Record<string, unknown>)
  } catch {
    return {}
  }
}

function readJsonArray(key: string): unknown[] | null {
  if (typeof window === 'undefined') return null
  try {
    const raw = localStorage.getItem(key)
    if (!raw) return null
    const parsed = JSON.parse(raw) as unknown
    return Array.isArray(parsed) ? parsed : null
  } catch {
    return null
  }
}

function writeLastHomeQuery(record: Record<string, string>): void {
  if (typeof window === 'undefined') return
  try {
    const payload = JSON.stringify(record)
    localStorage.setItem(LAST_HOME_QUERY_KEY, payload)
    sessionStorage.setItem(LAST_HOME_QUERY_KEY, payload)
  } catch {
    /* ignore quota / private mode */
  }
}

function loadLastHomeQuery(): Record<string, string> {
  if (typeof window === 'undefined') return {}
  try {
    const fromLocal = parseStoredQueryRecord(localStorage.getItem(LAST_HOME_QUERY_KEY))
    if (Object.keys(fromLocal).length) return fromLocal
    return parseStoredQueryRecord(sessionStorage.getItem(LAST_HOME_QUERY_KEY))
  } catch {
    return {}
  }
}

/** Older per-field keys, used only when the unified snapshot is missing that param. */
function backfillLegacyHomeQuery(query: Record<string, string>): Record<string, string> {
  if (typeof window === 'undefined') return query
  const out = { ...query }
  const csvFromIds = (key: string, min = 0): string => {
    const ids = readJsonArray(key)
    if (!ids?.length) return ''
    return ids
      .map(Number)
      .filter((n) => Number.isFinite(n) && n >= min)
      .join(',')
  }
  const csvFromNames = (key: string): string => {
    const names = readJsonArray(key)
    if (!names?.length) return ''
    return names.map(String).filter(Boolean).join(',')
  }
  if (!out.langs) {
    const langs = csvFromIds('selectedLanguages')
    if (langs) out.langs = langs
  }
  if (!out.collections) {
    const collections = csvFromIds('selectedCollections', 1)
    if (collections) out.collections = collections
  }
  if (!out.username) {
    const username = csvFromNames('selectedUsernames')
    if (username) out.username = username
  }
  if (!out.exclude_usernames) {
    const exclude = csvFromNames('excludeUsernames')
    if (exclude) out.exclude_usernames = exclude
  }
  if (!out.wave_source) {
    const stored = localStorage.getItem('waveSource')
    if (stored) out.wave_source = stored
  }
  if (!out.group_by_thread && localStorage.getItem('mailSearch_groupByThread') === 'true') {
    out.group_by_thread = 'true'
  }
  return out
}

/**
 * One restore rule for every home param (`langs`, `collections`, `username`, …):
 * stored snapshot first, current URL keys overlay (URL wins).
 */
export function resolveHomeQuery(current: LocationQuery): Record<string, string> {
  return pickHomeQuery(restorableHomeQuery(current) ?? current)
}

/** Persist a complete home URL. Bare `/` (no preserved keys) does not wipe storage. */
function saveLastHomeQuery(query: LocationQuery | Record<string, unknown>): Record<string, string> {
  const picked = pickHomeQuery(query)
  if (Object.keys(picked).length === 0) return picked
  writeLastHomeQuery(picked)
  return picked
}

/** Compact, persist, and return the query to `router.push`. */
export function commitHomeQuery(query: Record<string, unknown>): Record<string, string> {
  const compacted = compactQuery(query)
  saveLastHomeQuery(compacted)
  return compacted
}

/** Copy filter fields from the URL only when those keys are present. */
export function applyCombinedFiltersFromQuery(
  current: CombinedFiltersUrlState,
  query: LocationQuery
): CombinedFiltersUrlState {
  const fromQuery = combinedFiltersFromQuery(query)
  const next = { ...current }
  if (query.semantic !== undefined) next.isSemantic = fromQuery.isSemantic
  if (query.langs !== undefined) next.selectedLanguages = fromQuery.selectedLanguages
  if (query.collections !== undefined) next.selectedCollections = fromQuery.selectedCollections
  if (query.username !== undefined) next.usernames = fromQuery.usernames
  if (query.exclude_usernames !== undefined) next.excludeUsernames = fromQuery.excludeUsernames
  if (query.selmaho !== undefined) next.selmaho = fromQuery.selmaho
  if (query.word_type !== undefined) next.word_type = fromQuery.word_type
  if (query.source_langid !== undefined) next.source_langid = fromQuery.source_langid
  next.searchInPhrases = true
  next.includePopularCollections = fromQuery.includePopularCollections
  if (query.isExpanded !== undefined) next.isExpanded = fromQuery.isExpanded
  return next
}

/** Per-key validators for stored home prefs (a corrupt/old snapshot must never break the page). */
const POSITIVE_INT_CSV = /^\d+(,\d+)*$/
const STORED_PREF_VALIDATORS: Record<string, (v: string) => boolean> = {
  mode: (v) => HOME_SEARCH_MODES.has(v),
  semantic: (v) => v === 'true' || v === 'false',
  langs: (v) => POSITIVE_INT_CSV.test(v),
  collections: (v) => POSITIVE_INT_CSV.test(v),
  word_type: (v) => POSITIVE_INT_CSV.test(v),
  source_langid: (v) => /^\d+$/.test(v),
  selmaho: (v) => v.length <= 64,
  username: (v) => v.length <= 512,
  exclude_usernames: (v) => v.length <= 512,
  popular_collections: (v) => v === '0',
  isExpanded: (v) => v === 'true',
  group_by_thread: (v) => v === 'true',
  wave_source: (v) => ['all', 'jbotcan', 'freeforums', 'comments', 'mail', 'wiki'].includes(v),
  sort_by: (v) => /^[a-z_]{1,32}$/.test(v),
  sort_order: (v) => v === 'asc' || v === 'desc',
}

/**
 * Saved home preferences to merge into a bare/partial home URL (client only).
 * Transient keys (`q`, `page`, `definition_id`) are never restored. URL keys win per-key.
 * Returns the merged query when it adds anything, otherwise `null` (no navigation needed).
 */
export function restorableHomeQuery(current: LocationQuery): Record<string, string> | null {
  if (typeof window === 'undefined') return null
  const snapshot = loadLastHomeQuery()
  // An omitted field in a complete snapshot can mean the user cleared that filter.
  let stored = snapshot
  if (!Object.keys(snapshot).length) {
    try {
      stored = backfillLegacyHomeQuery(snapshot)
    } catch {
      return null
    }
  }
  const currentCompact = compactQuery(current as Record<string, unknown>)
  const dictionary = current.scope === 'dictionary' || current.mode === 'dictionary'
  const added: Record<string, string> = {}
  for (const [key, value] of Object.entries(stored)) {
    if (
      dictionary &&
      (key === 'wave_source' ||
        key === 'group_by_thread' ||
        (key === 'mode' && value !== 'dictionary'))
    )
      continue
    const validate = STORED_PREF_VALIDATORS[key]
    if (!validate || !validate(value)) continue
    if (current[key] !== undefined) continue
    added[key] = value
  }
  if (!Object.keys(added).length) return null
  return { ...added, ...currentCompact }
}
