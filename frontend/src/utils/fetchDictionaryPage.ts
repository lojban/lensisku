import { fastSearchDefinitions, searchDefinitions } from '@/api'
import { wordTypesToQueryParam, type CombinedFiltersUrlState } from '@/utils/routeQuery'

/** Use the same search and language filters for a dictionary count and its Activity results. */
export async function fetchDictionaryPage({
  filters,
  page,
  perPage,
  trimmedSearch,
  similarId,
  groupByThread,
  expandCollectionItemId,
  loggedIn,
  useSemantic,
  signal,
}: {
  filters: CombinedFiltersUrlState
  page: number
  perPage: number
  trimmedSearch: string
  similarId?: number | null
  groupByThread: boolean
  expandCollectionItemId?: number | null
  loggedIn: boolean
  useSemantic: boolean
  signal: AbortSignal
}) {
  const collectionIds = !similarId
    ? (filters.selectedCollections || []).filter((n: number) => Number.isFinite(n) && n > 0)
    : []
  const hasAuthors = !similarId && !!filters.usernames?.length
  const includePopular = !similarId && !!filters.includePopularCollections
  const usePriorityThenGlobal = collectionIds.length > 0 || hasAuthors || includePopular

  const params: Record<string, unknown> = {
    page,
    per_page: perPage,
    search: similarId ? undefined : trimmedSearch || undefined,
    definition_id: similarId || undefined,
    include_comments: true,
    username: filters.usernames?.length ? filters.usernames.join(',') : undefined,
    exclude_usernames: filters.excludeUsernames?.length
      ? filters.excludeUsernames.join(',')
      : undefined,
    group_by_thread: groupByThread,
    semantic: useSemantic,
  }

  if (filters.selectedLanguages.length > 0) {
    params.languages = filters.selectedLanguages.join(',')
  }
  if (!filters.selmaho) {
    params.word_type = wordTypesToQueryParam(filters.word_type)
  } else {
    params.selmaho = filters.selmaho
  }
  if (filters.source_langid && filters.source_langid !== 1) {
    params.source_langid = filters.source_langid
  }
  if (filters.searchInPhrases !== undefined && filters.searchInPhrases !== null) {
    params.search_in_phrases = filters.searchInPhrases
  }
  if (usePriorityThenGlobal) {
    params.include_global_group = true
    if (collectionIds.length) {
      params.collection_ids = collectionIds.join(',')
    }
    if (includePopular) params.include_popular_collections = true
  }
  if (expandCollectionItemId) {
    params.expand_collection_item = expandCollectionItemId
  }

  let response
  if (loggedIn || useSemantic) {
    response = await searchDefinitions(params, signal)
  } else {
    const fastParams = { ...params }
    delete fastParams.include_comments
    delete fastParams.definition_id
    response = await fastSearchDefinitions(fastParams, signal)
  }

  return response
}
