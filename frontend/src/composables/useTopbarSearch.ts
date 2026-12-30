import {
  inject,
  onBeforeUnmount,
  provide,
  reactive,
  watch,
  shallowRef,
  type InjectionKey,
  type ShallowRef,
} from 'vue'

import type { SearchSource } from '@/utils/routeQuery'

type SearchHandler = (search: { query: string; mode: string }) => void
const key: InjectionKey<ShallowRef<SearchHandler | undefined>> = Symbol('topbar search')

// Links must see the latest keystroke even before the debounced search runs.
const draftKey: InjectionKey<ShallowRef<string | undefined>> = Symbol('topbar draft')

export function useTopbarDraft() {
  return inject(draftKey)
}

// Display only. The next page still requests fresh results and totals.
const countsKey: InjectionKey<Map<SearchSource, number>> = Symbol('last source counts')

export function useLastSourceCounts() {
  return inject(countsKey, () => new Map<SearchSource, number>(), true)
}

export function provideTopbarSearch(viewer: () => number) {
  const counts = reactive(new Map<SearchSource, number>())
  provide(countsKey, counts)
  watch(viewer, () => counts.clear(), { flush: 'sync' })
  provide(draftKey, shallowRef<string>())
  provide(key, shallowRef<SearchHandler>())
}

export function useTopbarSearch() {
  return inject(key)
}

// The active page owns filter serialization and pagination resets.
export function usePageSearch(handler: SearchHandler) {
  const active = useTopbarSearch()
  if (!active) return
  active.value = handler
  onBeforeUnmount(() => {
    if (active.value === handler) active.value = undefined
  })
}
