import { nextTick } from 'vue'
import { normalizeSearchQuery } from '@/utils/searchQueryUtils'

/**
 * Live search runs while the user types (debounced), so once its results are displayed the
 * search box should drop focus: on phones that closes the on-screen keyboard.
 * Mark live search fields with data-live-search on the <input> (see SearchInput.vue).
 */
const LIVE_SEARCH_SELECTOR = 'input[data-live-search]'

/** Quiet time after the last keystroke before an instant (client-side) filter counts as "stopped typing". */
const LIVE_SEARCH_IDLE_BLUR_MS = 700

const normalize = (value: unknown): string =>
  String(normalizeSearchQuery(String(value ?? '')) ?? '').trim()

function focusedLiveSearchInput(): HTMLInputElement | null {
  if (typeof document === 'undefined') return null
  const active = document.activeElement
  if (!(active instanceof HTMLInputElement)) return null
  return active.matches(LIVE_SEARCH_SELECTOR) ? active : null
}

/**
 * Blur the focused live-search input if it still holds the query these results were fetched for.
 * If the user kept typing while the request was in flight, the box holds a newer query and keeps focus.
 * An empty query (cleared search) never blurs, so clearing keeps the box ready for the next search.
 */
export async function blurLiveSearchAfterResults(resultsQuery: unknown): Promise<void> {
  await nextTick()
  const input = focusedLiveSearchInput()
  if (!input) return
  const expected = normalize(resultsQuery)
  if (!expected) return
  if (normalize(input.value) !== expected) return
  input.blur()
}

/**
 * For searches that filter instantly on every keystroke (no debounce, or a debounce shorter than a
 * typing pause): call the returned function whenever the query changes. It blurs the focused
 * live-search input once the user has not changed the query for delayMs.
 */
export function createIdleLiveSearchBlur(delayMs = LIVE_SEARCH_IDLE_BLUR_MS): {
  schedule: (query: unknown) => void
  cancel: () => void
} {
  let timer: ReturnType<typeof setTimeout> | null = null
  const cancel = () => {
    if (timer !== null) {
      clearTimeout(timer)
      timer = null
    }
  }
  const schedule = (query: unknown) => {
    cancel()
    if (typeof window === 'undefined') return
    const expected = normalize(query)
    if (!expected) return
    timer = setTimeout(() => {
      timer = null
      const input = focusedLiveSearchInput()
      if (!input) return
      if (normalize(input.value) !== expected) return
      input.blur()
    }, delayMs)
  }
  return { schedule, cancel }
}
