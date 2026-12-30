import {
  inject,
  onBeforeUnmount,
  provide,
  shallowRef,
  type InjectionKey,
  type ShallowRef,
} from 'vue'

type SearchHandler = (search: { query: string; mode: string }) => void
const key: InjectionKey<ShallowRef<SearchHandler | undefined>> = Symbol('topbar search')

// Links must see the latest keystroke even before the debounced search runs.
const draftKey: InjectionKey<ShallowRef<string | undefined>> = Symbol('topbar draft')

export function useTopbarDraft() {
  return inject(draftKey)
}

export function provideTopbarSearch() {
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
