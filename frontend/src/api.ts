import type { CollectionFullExportFile } from '@/utils/collectionExport'
import i18n from '@/i18n'
import { isValsiRegexQuery } from '@/utils/searchQueryUtils'
import axios, {
  AxiosHeaders,
  type AxiosInstance,
  type AxiosResponse,
  type InternalAxiosRequestConfig,
  type RawAxiosResponseHeaders,
} from 'axios'

const apiBaseUrl = import.meta.env.VITE_BASE_URL ?? '/api'

/** Encode a username for a single `/users/{username}/...` path segment (e.g. `foo@jbotcan`). */
function userPathSegment(username: string): string {
  return encodeURIComponent(username)
}

/** Injected by useAuth / setAuthInstance for token refresh on 401. */
export interface ApiAuthInstance {
  state: { accessToken: string }
  refreshAccessToken: () => Promise<boolean | undefined>
  logout: () => void | Promise<void>
}

type RetryableRequestConfig = InternalAxiosRequestConfig & {
  _retry?: boolean
}

let isRefreshing = false
const refreshSubscribers: Array<(token: string) => void> = []
let authInstance: ApiAuthInstance | null = null

export const setAuthInstance = (auth: ApiAuthInstance | null) => {
  authInstance = auth
}

// Create axios instance with base URL
export const api: AxiosInstance = axios.create({
  baseURL: apiBaseUrl,
  responseType: 'json',
  timeout: 60000,
  transformResponse: [
    (data: unknown, headers?: RawAxiosResponseHeaders) => {
      const ct = headers?.['content-type']
      const contentType = Array.isArray(ct) ? ct[0] : ct
      if (typeof contentType === 'string' && contentType.includes('image/')) {
        return data
      }
      return typeof data === 'string' ? JSON.parse(data) : data
    },
  ],
})

type ApiErrorBody = { error?: unknown; message?: unknown; code?: unknown; error_id?: unknown }

/** Backend message for Postgres-rejected input (see `client_error_for_sql_state`). */
const GENERIC_INVALID_INPUT = 'Validation error: Invalid input'

/**
 * Replace the backend's generic English text for coded errors with a localized message,
 * so every page that shows `response.data.error` / `.message` stays user friendly.
 */
function localizeApiError(error: unknown): void {
  const data = (error as { response?: { data?: unknown } }).response?.data
  if (!data || typeof data !== 'object') return
  const body = data as ApiErrorBody
  let text: string | null = null
  if (body.code === 'internal_error') {
    text = i18n.global.t('apiErrors.serverError', { id: String(body.error_id ?? '') })
  } else if (body.code === 'conflict') {
    text = i18n.global.t('apiErrors.conflict')
  } else if (body.code === 'bad_request' && body.error === GENERIC_INVALID_INPUT) {
    text = i18n.global.t('apiErrors.invalidInput')
  }
  if (text !== null) {
    body.error = text
    body.message = text
  }
}

api.interceptors.response.use(
  (response: AxiosResponse) => {
    return response
  },
  async (error: unknown) => {
    localizeApiError(error)
    const err = error as { config?: RetryableRequestConfig; response?: { status?: number } }
    const originalRequest = err.config
    if (!originalRequest) {
      return Promise.reject(error)
    }

    if (err.response?.status === 401 && !originalRequest._retry) {
      const requestUrl = originalRequest.url ?? ''
      const isAuthEndpoint =
        requestUrl === '/auth/login' ||
        requestUrl === '/auth/logout' ||
        requestUrl === '/auth/refresh' ||
        requestUrl === '/auth/guest' ||
        requestUrl.startsWith('/auth/oauth/')

      if (isAuthEndpoint) {
        if (originalRequest.url === '/auth/refresh' && authInstance) {
          authInstance.logout()
        }
        return Promise.reject(error)
      }

      const usedGuest =
        !localStorage.getItem('accessToken') && !!localStorage.getItem('lensisku_guest_session')

      if (isRefreshing) {
        return new Promise((resolve) => {
          refreshSubscribers.push((token: string) => {
            if (!originalRequest.headers) {
              originalRequest.headers = new AxiosHeaders()
            }
            originalRequest.headers.Authorization = `Bearer ${token}`
            resolve(api(originalRequest))
          })
        })
      }

      originalRequest._retry = true
      isRefreshing = true

      try {
        if (usedGuest) {
          const { refreshGuestAccessToken } = await import('@/composables/useGuestSession')
          const guestToken = await refreshGuestAccessToken()
          isRefreshing = false
          if (guestToken) {
            refreshSubscribers.forEach((callback) => callback(guestToken))
            refreshSubscribers.length = 0
            if (!originalRequest.headers) {
              originalRequest.headers = new AxiosHeaders()
            }
            originalRequest.headers.Authorization = `Bearer ${guestToken}`
            return api(originalRequest)
          }
          refreshSubscribers.length = 0
          return Promise.reject(error)
        }

        if (!authInstance) {
          throw new Error('Auth instance not initialized')
        }

        const refreshed = await authInstance.refreshAccessToken()
        isRefreshing = false

        if (refreshed) {
          refreshSubscribers.forEach((callback) => callback(authInstance!.state.accessToken))
          refreshSubscribers.length = 0
          if (!originalRequest.headers) {
            originalRequest.headers = new AxiosHeaders()
          }
          originalRequest.headers.Authorization = `Bearer ${authInstance.state.accessToken}`
          return api(originalRequest)
        } else {
          authInstance.logout()
          return Promise.reject(error)
        }
      } catch (refreshErr) {
        isRefreshing = false
        refreshSubscribers.length = 0

        if (!usedGuest && authInstance) {
          authInstance.logout()
        }
        return Promise.reject(refreshErr)
      }
    }
    return Promise.reject(error)
  }
)

api.interceptors.request.use(
  (config: InternalAxiosRequestConfig) => {
    if (typeof window === 'undefined') return config
    const accessToken = localStorage.getItem('accessToken')
    let guestToken: string | null = null
    if (!accessToken) {
      try {
        const raw = localStorage.getItem('lensisku_guest_session')
        if (raw) {
          const parsed = JSON.parse(raw) as { access_token?: string }
          guestToken = parsed.access_token || null
        }
      } catch {
        guestToken = null
      }
    }
    const token = accessToken || guestToken

    if (token) {
      if (!config.headers) {
        config.headers = new AxiosHeaders()
      }
      config.headers.Authorization = `Bearer ${token}`
    }

    return config
  },
  (error: unknown) => Promise.reject(error)
)

// API endpoints
export const getMessageDetails = (id: number | string) => api.get(`/mail/message/${id}`)
export const voteSpamMessage = (messageId: number | string) =>
  api.post(`/mail/messages/${messageId}/spam-vote`)

export const getBulkImportClients = () => api.get('/jbovlaste/bulk-import/clients')

export const getBulkImportClientDefinitions = (
  clientId: string | number,
  params?: Record<string, unknown>
) =>
  api.get(`/jbovlaste/bulk-import/clients/${encodeURIComponent(clientId)}/definitions`, { params })

export const cancelBulkImport = (clientId: string | number) =>
  api.post(`/jbovlaste/bulk-import/cancel/${encodeURIComponent(clientId)}`)
export const deleteBulkDefinitions = (clientId: string | number) =>
  api.post(`/jbovlaste/bulk-import/delete/${encodeURIComponent(clientId)}`)

export const getThread = (params?: Record<string, unknown>) => api.get('/mail/thread', { params })

export const login = (credentials: Record<string, unknown>) => api.post('/auth/login', credentials)
export const signup = (userData: Record<string, unknown>) => api.post('/auth/signup', userData)

export const listOAuthProviders = () => api.get<{ providers: string[] }>('/auth/oauth/providers')

export const startOAuthAuthorize = (provider: string, returnTo?: string) =>
  api.get<{ authorize_url: string }>(`/auth/oauth/${encodeURIComponent(provider)}/authorize`, {
    params: returnTo ? { return_to: returnTo } : undefined,
  })

export const completeOAuth = (provider: string, body: { code: string; state: string }) =>
  api.post<{
    access_token: string
    refresh_token: string
    username: string
    return_to?: string | null
  }>(`/auth/oauth/${encodeURIComponent(provider)}`, body)
export const performBackendLogout = () => {
  const config = {
    headers: { Authorization: `Bearer ${localStorage.getItem('accessToken')}` },
  }
  return api.post('/auth/logout', {}, config)
}

export const getProfile = () => api.get('/auth/profile')
export const updateProfile = (profileData: Record<string, unknown>) =>
  api.put('/auth/profile', profileData)
export const getUserProfile = (username: string) =>
  api.get(`/users/${userPathSegment(username)}/profile`)

export const listUsers = (params?: Record<string, unknown>) => api.get('/users', { params })

export const getLanguages = () => api.get('/language/languages')
export const createLanguage = (body: Record<string, unknown>) =>
  api.post('/language/languages', body)
export const updateLanguage = (id: number, body: Record<string, unknown>) =>
  api.put(`/language/languages/${id}`, body)
export const fetchDefinitionsTypes = () => api.get(`/jbovlaste/types`)
export const analyzeWord = (word: string, sourceLangId = 1) =>
  api.post('/language/analyze_word', { word, source_langid: sourceLangId })
export const addValsi = (valsiData: Record<string, unknown>) =>
  api.post('/jbovlaste/valsi', valsiData)
export const checkRafsiOverlap = (params: { rafsi: string; word?: string; valsi_id?: number }) =>
  api.get('/jbovlaste/rafsi_overlap', { params })
export const searchDefinitions = (params: Record<string, unknown>, signal?: AbortSignal) => {
  const endpoint =
    params.semantic && !isValsiRegexQuery(params.search)
      ? '/jbovlaste/semantic-search'
      : '/jbovlaste/definitions'
  const finalParams = { ...params }
  if (finalParams.source_langid === 1) {
    delete finalParams.source_langid
  }
  return api.get(endpoint, { params: finalParams, signal })
}

export const fastSearchDefinitions = (params: Record<string, unknown>, signal?: AbortSignal) => {
  const finalParams: Record<string, unknown> = { ...params, fast: true }
  if (finalParams.source_langid === 1) {
    delete finalParams.source_langid
  }
  return api.get('/jbovlaste/definitions', { params: finalParams, signal })
}

/** Semantic similarity graph: top-K definitions near the query embedding + k-NN edges (no raw vectors). */
export const fetchSemanticGraph = (params: Record<string, unknown>, signal?: AbortSignal) => {
  const finalParams = { ...params }
  if (finalParams.source_langid === 1) {
    delete finalParams.source_langid
  }
  return api.get('/jbovlaste/semantic-graph', { params: finalParams, signal })
}
type EntryParams = { source_langid?: string; highlight_definition_id?: string }
export type EntrySource = { valsiid: number; source_langid: number; tag: string; name: string }
export const getEntrySources = (params: EntryParams & { word: string; source_tag?: string }) =>
  api.get<{ word: string; sources: EntrySource[]; selected_id: number | null }>(
    '/jbovlaste/entry-sources',
    { params }
  )

export const getValsiDetails = (id: number | string, params?: EntryParams) =>
  api.get('/jbovlaste/valsi/' + encodeURIComponent(String(id)), { params })
export const getValsiDefinitions = (id: number | string, params?: EntryParams) =>
  api.get('/jbovlaste/valsi/' + encodeURIComponent(String(id)) + '/definitions', { params })

export const getValsiSoundBlob = (idOrWord: string | number) =>
  api.get(`/jbovlaste/valsi/${encodeURIComponent(String(idOrWord))}/sound`, {
    responseType: 'blob',
  })
export const validateMathJax = (text: string) => api.post('/language/validate_mathjax', { text })
export const updateValsi = (id: number | string, valsiData: Record<string, unknown>) =>
  api.put(`/jbovlaste/valsi/${id}`, valsiData)
export const getDefinition = (id: number | string) => api.get(`/jbovlaste/definition/${id}`)
export const addComment = (body: Record<string, unknown>) => api.post(`/comments`, body)
export const fetchComments = (queryString: string) => api.get(`/comments/thread?${queryString}`)

export const getValsiAndDefinitionDetails = async (
  valsiId: number | string,
  definitionId: number | string | null | undefined
) => {
  const defRes = definitionId ? await getDefinition(definitionId) : null
  if (defRes?.data.type_name === 'wiki') {
    // Wiki discussions use definition details, without a dictionary lookup.
    return {
      valsi: {
        valsi: {
          valsiid: defRes.data.valsiid,
          word: defRes.data.valsiword,
          type_name: 'wiki',
        },
      },
      definition: defRes.data,
    }
  }
  const valsiRes = await getValsiDetails(valsiId)
  return {
    valsi: valsiRes.data,
    definition: defRes?.data ?? null,
  }
}

export const getRecentChanges = (params?: Record<string, unknown>, signal?: AbortSignal) =>
  api.get('/jbovlaste/changes', { params, signal })

export const voteDefinition = (definitionId: number | string, downvote = false) =>
  api.post('/jbovlaste/vote', {
    definition_id: definitionId,
    downvote,
  })

export const getBulkVotes = (params: Record<string, unknown>) =>
  api.post('/jbovlaste/votes', params)

export const getVersionHistory = (
  definitionId: number | string,
  params?: Record<string, unknown>
) => api.get(`/versions/${definitionId}/history`, { params })

export const getVersionDiff = (fromVersion: number | string, toVersion: number | string) =>
  api.get(`/versions/diff`, {
    params: { from_version: fromVersion, to_version: toVersion },
  })

export const revertToVersion = (versionId: number | string) =>
  api.post(`/versions/${versionId}/revert`)

export const getSubscriptionState = (valsiId: number | string) =>
  api.get(`/subscriptions/${valsiId}/state`)

export const subscribeToValsi = (valsiId: number | string, triggerType: string) =>
  api.post('/subscriptions/subscribe', {
    valsi_id: valsiId,
    trigger_type: triggerType,
  })

export const unsubscribeFromValsi = (valsiId: number | string, triggerType: string) =>
  api.post(`/subscriptions/${valsiId}/unsubscribe/${triggerType}`)

export const getCollections = (params?: Record<string, unknown>) =>
  api.get('/collections', { params })

/** Which of the current user's collections already include this definition or collection item. */
export const getCollectionMembership = (data: { definition_id?: number; item_id?: number }) =>
  api.post('/collections/membership', data)

/** Parallel membership checks for search-result cards (same order as `items`). */
export const getCollectionMembershipBatch = (data: {
  items: Array<{ definition_id?: number; item_id?: number }>
}) => api.post('/collections/membership/batch', data)

export const getPublicCollections = (params?: Record<string, unknown>) =>
  api.get('/collections/public', { params })

/** Mixed collection + user rows for the combined search filter picker. */
export const searchCollectionsAndUsers = (params?: Record<string, unknown>, signal?: AbortSignal) =>
  api.get('/collections/users-and-collections', { params, signal })

export const getCollection = (id: number | string) => api.get(`/collections/${id}`)

export const createCollection = (data: Record<string, unknown>) => api.post('/collections', data)

export const updateCollection = (id: number | string, data: Record<string, unknown>) =>
  api.put(`/collections/${id}`, data)

export const deleteCollection = (id: number | string) => api.delete(`/collections/${id}`)

export const addCollectionItem = (collectionId: number | string, data: Record<string, unknown>) =>
  api.post(`/collections/${collectionId}/items`, data)

export const updateItemPosition = (
  collectionId: number | string,
  itemId: number | string,
  position: number
) =>
  api.put(`/collections/${collectionId}/items/${itemId}/position`, {
    position,
  })

export const removeCollectionItem = (collectionId: number | string, itemId: number | string) =>
  api.delete(`/collections/${collectionId}/items/${itemId}`)

export const bulkRemoveCollectionItems = (collectionId: number | string, itemIds: number[]) =>
  api.post(`/collections/${collectionId}/items/bulk-remove`, { item_ids: itemIds })

/**
 * Add a batch of existing dictionary definitions to a collection.
 * Idempotent server-side (already-present definitions come back as `skipped`).
 */
export const bulkAddDefinitionsToCollection = (
  collectionId: number | string,
  definitionIds: number[],
  notes?: string
) =>
  api.post(`/collections/${collectionId}/items/bulk-add`, {
    definition_ids: definitionIds,
    notes: notes || undefined,
  })

export const listCollectionItems = (
  collectionId: number | string,
  params?: Record<string, unknown>,
  signal?: AbortSignal
) => api.get(`/collections/${collectionId}/items`, { params, signal })

/** Search items across many collections in one request (`collection_ids=1,2,3`). */
export const searchItemsInCollections = (params: Record<string, unknown>, signal?: AbortSignal) =>
  api.get('/collections/items/search', { params, signal })

export const listCustomTextBulkItems = (collectionId: number | string) =>
  api.get(`/collections/${collectionId}/items/custom-text-bulk`)

export const bulkUpdateCustomTextItems = (collectionId: number | string, data: unknown) =>
  api.put(`/collections/${collectionId}/items/custom-text-bulk`, data)

/** Raw ZIP body (`application/zip`) with `manifest.json` + image files. */
export const uploadCollectionMediaBulkZip = (collectionId: number | string, zipBlob: Blob) =>
  api.post(`/collections/${collectionId}/items/media-bulk-zip`, zipBlob, {
    headers: { 'Content-Type': 'application/zip' },
    timeout: 600_000,
  })

export const searchItems = (
  params: { user_id: number | string; q: string },
  signal?: AbortSignal
) =>
  api.get(`/collections/${params.user_id}/search`, {
    params: {
      q: params.q,
    },
    signal,
  })

export const cloneCollection = (collectionId: number | string) =>
  api.post(`/collections/${collectionId}/clone`)

export const mergeCollection = (data: Record<string, unknown>) =>
  api.post(`/collections/merge`, data)

export const exportDictionary = (language: string, params: string, signal?: AbortSignal) =>
  api.get(`/export/dictionary/${language}?${params}`, {
    signal,
    responseType: 'blob',
    timeout: 300000,
  })

export const downloadPublicCollection = (id: number | string, format: string) =>
  api.get<Blob>(`/export/collections/${id}/${format}`, { responseType: 'blob', timeout: 300000 })

export const exportSearchResults = (params: Record<string, unknown>) =>
  api.get('/export/search', {
    params,
    responseType: 'blob',
    timeout: 300000,
  })

export const importCollectionFull = (data: CollectionFullExportFile) =>
  api.post('/collections/import/full', data)

export const listCachedExports = () => api.get('/export/cached')

export const getApiBaseUrl = () => (import.meta.env.VITE_BASE_URL ?? '/api').replace(/\/$/, '')

/** GET list / POST create `/assistant/chats`. */
export const getAssistantChatsCollectionUrl = () => `${getApiBaseUrl()}/assistant/chats`

/** GET/PUT/DELETE `/assistant/chats/:id` — not the SSE stream. */
export const getAssistantChatUrl = (chatId: string) =>
  `${getApiBaseUrl()}/assistant/chats/${encodeURIComponent(chatId)}`

/**
 * POST streams `text/event-stream` SSE; use `fetch()` + `response.body`, not axios (JSON-only).
 */
export const getAssistantChatStreamPostUrl = (chatId: string) =>
  `${getAssistantChatUrl(chatId)}/stream`

/** Anonymous stream: POST full `messages` JSON (no DB chat id). */
export const getAssistantPublicStreamPostUrl = () => `${getApiBaseUrl()}/assistant/chat/stream`

export const suggestWikiTitleFromComment = (commentId: number | string) =>
  api.post<{ title: string }>('/assistant/wiki-title-from-comment', {
    comment_id: Number(commentId),
  })

export const getAuthHeaders = (): Record<string, string> => {
  const token = typeof window !== 'undefined' ? localStorage.getItem('accessToken') : null
  return token ? { Authorization: `Bearer ${token}` } : {}
}

export const deleteComment = async (commentId: number | string) => {
  return await api.delete(`/comments/${commentId}`)
}

export const toggleBookmark = (commentId: number | string, bookmark: boolean) =>
  api.post('/comments/bookmark', {
    comment_id: commentId,
    action: bookmark,
  })

export const toggleReaction = async (commentId: number | string, reaction: string) =>
  api.post('/comments/reactions', {
    comment_id: commentId,
    reaction,
  })

export const getBookmarks = (params?: Record<string, unknown>) =>
  api.get('/comments/bookmarks', { params })
export const getMyReactions = (params?: Record<string, unknown>) =>
  api.get('/comments/reactions/my', { params })

export const getUserComments = (username: string, params?: Record<string, unknown>) =>
  api.get(`/users/${userPathSegment(username)}/comments`, { params })

export const getUserDefinitions = (username: string, params?: Record<string, unknown>) =>
  api.get(`/users/${userPathSegment(username)}/definitions`, { params })

export const getUserVotes = (params?: Record<string, unknown>) =>
  api.get(`/users/votes`, { params })

export const resendConfirmation = (email: string) =>
  api.post('/auth/resend-confirmation', { email })
export const confirmEmail = (token: string) => api.post('/auth/confirm-email', { token })

export const requestPasswordReset = (email: string) =>
  api.post('/auth/request_password_reset', { email })
export const restorePassword = (data: Record<string, unknown>) =>
  api.post('/auth/restore_password', data)

export const createFlashcard = async (
  collectionId: number | string,
  data: Record<string, unknown>
) => {
  return api.post(`/flashcards/${collectionId}`, data)
}

export const updateCardPosition = async (cardId: number | string, newPosition: number) => {
  return api.patch(`/flashcards/${cardId}/position`, {
    position: newPosition,
  })
}

export const getFlashcards = async (params?: Record<string, unknown>) => {
  return api.get('/flashcards', { params })
}

export const getDueCards = async (params?: Record<string, unknown>) => {
  return api.get('/flashcards/due', { params })
}

export const reviewFlashcard = async (data: Record<string, unknown>) => {
  return api.post(`/flashcards/${data.flashcard_id}/review`, data)
}

export const submitFillinAnswer = async (data: Record<string, unknown>) => {
  return api.post(`/flashcards/${data.flashcard_id}/fillin`, data)
}

export const submitQuizAnswer = async (data: Record<string, unknown>) => {
  return api.post('/flashcards/quiz/submit', data)
}

export const deleteFlashcard = async (flashcardId: number | string) => {
  return api.delete(`/flashcards/${flashcardId}`)
}

export const snoozeFlashcard = async (flashcardId: number | string) => {
  return api.post(`/flashcards/${flashcardId}/snooze`)
}

export const importFromCollection = (data: Record<string, unknown>) =>
  api.post('/flashcards/collection/import', data)

export const getStreak = async (days = 7) => {
  return api.get('/flashcards/streak', { params: { days } })
}

/** Public Lingo leaderboard (flashcard review XP). Optional auth enriches `me`. */
export const getLingoLeaderboard = (params?: { limit?: number }) =>
  api.get('/lingo/leaderboard', { params })

export const mergeProgress = async (data: Record<string, unknown>) => {
  return api.post('/flashcards/progress/merge', data)
}

export const list_comments = (params?: Record<string, unknown>, signal?: AbortSignal) =>
  api.get('/comments/list', { params, signal })

export const list_definitions = (params: Record<string, unknown>, signal?: AbortSignal) => {
  const finalParams = { ...params }
  if (finalParams.source_langid === 1) {
    delete finalParams.source_langid
  }
  return api.get('/jbovlaste/definitions/list', { params: finalParams, signal })
}

export const addCardsToLevel = async (levelId: number | string, data: Record<string, unknown>) => {
  return api.post(`/flashcards/cards/${levelId}`, data)
}

export const createLevel = async (collectionId: number | string, data: Record<string, unknown>) => {
  return api.post(`/flashcards/levels/${collectionId}`, data)
}

export const updateLevel = async (levelId: number | string, data: Record<string, unknown>) => {
  return api.put(`/flashcards/levels/${levelId}`, data)
}

export const getLevels = async (collectionId: number | string) => {
  return api.get(`/flashcards/levels/${collectionId}`)
}

/** Opt-in: overwrite directions for one level via the challenge-mix assigner. */
export const applyChallengeMixToLevel = async (levelId: number | string) => {
  return api.post(`/flashcards/levels/${levelId}/apply-challenge-mix`)
}

/** Opt-in: overwrite directions for every level in a collection. */
export const applyChallengeMixToCollection = async (collectionId: number | string) => {
  return api.post(`/flashcards/collections/${collectionId}/apply-challenge-mix`)
}

/** Cards of a level become `auto`: the server picks the question type per review. */
export const convertLevelToAuto = async (levelId: number | string) => {
  return api.post(`/flashcards/levels/${levelId}/convert-to-auto`)
}

export const convertCollectionToAuto = async (collectionId: number | string) => {
  return api.post(`/flashcards/collections/${collectionId}/convert-to-auto`)
}

export type ChallengeMode = 'off' | 'fixed' | 'auto'

export interface CourseSettings {
  auto_challenge_mix: boolean
  challenge_mode: ChallengeMode
}

export const getCourseSettings = async (collectionId: number | string) => {
  return api.get<CourseSettings>(`/flashcards/collections/${collectionId}/settings`)
}

export const updateCourseSettings = async (
  collectionId: number | string,
  data: Partial<CourseSettings>
) => {
  return api.put<CourseSettings>(`/flashcards/collections/${collectionId}/settings`, data)
}

export interface ItemLevelEntry {
  item_id: number
  flashcard_id: number
  level_id: number
  level_name: string
  level_position: number
}

/** All level memberships of a collection's items in one request (no N+1). */
export const getCollectionItemLevels = async (collectionId: number | string) => {
  return api.get<ItemLevelEntry[]>(`/flashcards/collections/${collectionId}/item-levels`)
}

export interface LevelOrderEntry {
  level_id: number
  /** Full new ordered list of flashcard ids for this level. */
  flashcard_ids: number[]
}

/**
 * Owner-only batched course-order save (single transaction). Only the levels listed in
 * `levels` have their card lists replaced; `level_order`, when given, must list every level.
 */
export const saveCourseOrder = async (
  collectionId: number | string,
  payload: { levels: LevelOrderEntry[]; level_order?: number[]; unassigned_ids?: number[] }
) => {
  return api.put<{ updated_levels: number; reordered_levels: boolean }>(
    `/flashcards/collections/${collectionId}/course-order`,
    payload
  )
}

export const getCollectionFlashcardsPublic = async (collectionId: number | string) => {
  return api.get(`/collections/${collectionId}/flashcards`)
}

export const getLevelCards = async (levelId: number | string, page = 1, perPage = 10) => {
  return api.get(`/flashcards/levels/${levelId}/cards`, {
    params: {
      page,
      per_page: perPage,
    },
  })
}

export const removeCardFromLevel = async (
  levelId: number | string,
  flashcardId: number | string
) => {
  return api.delete(`/flashcards/levels/${levelId}/cards/${flashcardId}`)
}

export const deleteLevel = async (levelId: number | string) => {
  return api.delete(`/flashcards/levels/${levelId}`)
}

export const getProfileImage = (
  username: string,
  options: { cached?: boolean } = { cached: false }
) => {
  return `${apiBaseUrl}/users/${userPathSegment(username)}/profile-image?${options.cached ? '' : Date.now()}`
}

export const updateProfileImage = (imageData: FormData | Record<string, unknown>) => {
  return api.post('/users/profile-image', imageData)
}

export const removeProfileImage = () => {
  return api.delete('/users/profile-image')
}

export const getCollectionImage = (
  collectionId: number | string,
  options: { cached?: boolean } = { cached: false }
) => {
  return `${apiBaseUrl}/collections/${collectionId}/image?${options.cached ? '' : Date.now()}`
}

export const updateCollectionImage = (
  collectionId: number | string,
  imageData: Record<string, unknown>
) => {
  return api.post(`/collections/${collectionId}/image`, imageData)
}

export const removeCollectionImage = (collectionId: number | string) => {
  return api.delete(`/collections/${collectionId}/image`)
}

export const getTrendingComments = (params?: Record<string, unknown>) =>
  api.get('/comments/trending', { params })

export const getTopComments = () => api.get('/comments/top')

export async function listActivity(params: Record<string, unknown>, signal: AbortSignal) {
  const response = await api.get('/waves/listing', { params, signal })
  // Earlier v1 servers omit mixed counts. Only browse views need this fallback:
  // ranked search already supplies its own category totals.
  if (
    params.source === 'all' &&
    !params.search &&
    response.data.version === 1 &&
    !response.data.source_counts
  ) {
    const totals = await Promise.allSettled(
      ['discussions', 'wiki', 'mail'].map(async (source) => {
        const { data } = await api.get('/waves/listing', {
          params: { source, from: params.from, before: params.before, per_page: 1 },
          signal,
        })
        return [source, data.total]
      })
    )
    // A missing badge must not prevent the listing itself from rendering.
    response.data.source_counts = Object.fromEntries(
      totals.flatMap((result) => (result.status === 'fulfilled' ? [result.value] : []))
    )
  }
  return response
}

export const searchWaves = (params?: Record<string, unknown>, signal?: AbortSignal) =>
  api.get('/waves/search', { params, signal })
export const list_wave_threads = (params?: Record<string, unknown>, signal?: AbortSignal) =>
  api.get('/waves/threads', { params, signal })

export const getWikiArticle = (title: string, signal?: AbortSignal) =>
  api.get(`/wiki/${encodeURIComponent(title)}`, { signal })
export const getNativeWikiArticle = (word: string, signal?: AbortSignal) =>
  api.get(`/jbovlaste/valsi/${encodeURIComponent(word)}/wiki`, { signal })
export const getWikiByDefinitionId = (definitionId: number | string, signal?: AbortSignal) =>
  api.get(`/jbovlaste/valsi/wiki/by-definition/${definitionId}`, { signal })
export const renameWiki = (definitionId: number | string, data: { new_word: string }) =>
  api.post(`/jbovlaste/valsi/${definitionId}/wiki/rename`, data)

/** Author-only: reattach a dictionary definition to another valsi (get-or-create by word). */
export const renameDefinition = (definitionId: number | string, data: { new_word: string }) =>
  api.post(`/jbovlaste/valsi/${definitionId}/rename`, data)

export const getRoles = () => api.get('/auth/roles')
export const getPermissions = () => api.get('/auth/permissions')
export const createRole = (data: Record<string, unknown>) => api.post('/auth/roles', data)
export const updateRole = (roleName: string, data: Record<string, unknown>) =>
  api.put(`/auth/roles/${roleName}`, data)
export const deleteRole = (roleName: string, permissions: unknown[] = []) =>
  api.delete(`/auth/roles/${roleName}`, { data: { permissions } })

export const initiatePasswordChange = (data: Record<string, unknown>) =>
  api.post('/auth/change-password/initiate', data)

export const completePasswordChange = (data: Record<string, unknown>) =>
  api.post('/auth/change-password/complete', data)

export const getItemImage = async (
  collectionId: number | string,
  itemId: number | string,
  side: string
) => {
  return await api.get(`/collections/${collectionId}/items/${itemId}/image/${side}`, {
    responseType: 'blob',
  })
}

export const getItemSoundBlob = (collectionId: number | string, itemId: number | string) => {
  return api.get(`/collections/${collectionId}/items/${itemId}/sound`, {
    responseType: 'blob',
  })
}

/** Authenticated. Synthesizes Lojban text to Ogg Opus via Kokoro Martin (rate-limited server-side). */
export const generateKokoroTts = (data: { text: string; voice: string; speed?: number }) =>
  api.post('/collections/kokoro-tts', data, {
    responseType: 'blob',
    timeout: 120000,
  })

// --- Dialogue (duostories-style) cards ---
export const getDialogue = (itemId: number | string) => api.get(`/dialogue/items/${itemId}`)

export const getDialogueLineAudioBlob = (itemId: number | string, line: number) =>
  api.get(`/dialogue/items/${itemId}/lines/${line}/audio`, { responseType: 'blob' })

export const checkDialogueAnswer = (
  itemId: number | string,
  data: { question_index: number; answer: string; hint_used?: boolean }
) => api.post(`/dialogue/items/${itemId}/check`, data)

export const previewDialogue = (data: { text: string; item_id?: number | null }) =>
  api.post('/dialogue/preview', data)

export const generateDialogueAudio = (
  itemId: number | string,
  data: { line?: number | null; force?: boolean; voices?: Record<string, string> }
) => api.post(`/dialogue/items/${itemId}/audio`, data, { timeout: 600000 })

export const answerDialogue = (
  flashcardId: number | string,
  data: {
    attempt_id: string
    question_index: number | null
    answer: string
    hint_used: boolean
    finish: boolean
  }
) => api.post(`/dialogue/flashcards/${flashcardId}/answer`, data)

export const getBalance = () => api.get('/payments/balance')

export const createPaymentOrder = (amountCents: number) =>
  api.post<{ id: string }>('/payments/orders', { amount_cents: amountCents, currency: 'USD' })

export const capturePaymentOrder = (orderId: string) =>
  api.post<{ id: string }>(`/payments/orders/${encodeURIComponent(orderId)}/capture`)

export const assignRole = (user_id: number | string, role: string) =>
  api.post('/auth/assign-role', { user_id, role })

export const deleteDefinition = (id: number | string) => api.delete(`/jbovlaste/definition/${id}`)

export const linkDefinitions = (definitionId: number | string, translationId: number | string) =>
  api.post('/jbovlaste/definitions/link', {
    definition_id: parseInt(String(definitionId), 10),
    translation_id: parseInt(String(translationId), 10),
  })

export const unlinkDefinitions = (definitionId: number | string, translationId: number | string) =>
  api.delete(`/jbovlaste/definitions/link/${definitionId}/${translationId}`)

export const getDefinitionTranslations = (definitionId: number | string) =>
  api.get(`/jbovlaste/definitions/${definitionId}/translations`)

export const getDefinitionLink = (id: number | string) =>
  api.get(`/jbovlaste/definition-links/${id}`)

export const exportLinkedPairs = (fromLang: string | number, toLang: string | number) =>
  api.get('/jbovlaste/definitions/export-pairs', {
    params: { from_lang: fromLang, to_lang: toLang },
    responseType: 'blob',
  })
