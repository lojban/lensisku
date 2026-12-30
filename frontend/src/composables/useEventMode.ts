import { readonly, ref } from 'vue'
import type { EventMode } from '@/utils/routeQuery'

const key = 'lensisku:eventMode:v1'

function readMode(): EventMode {
  if (typeof window === 'undefined') return 'news'
  try {
    return window.localStorage.getItem(key) === 'events' ? 'events' : 'news'
  } catch {
    return 'news'
  }
}

const selected = ref<EventMode>(readMode())
export const preferredEventMode = readonly(selected)

export function rememberEventMode(mode: EventMode | undefined) {
  if (!mode || typeof window === 'undefined') return
  selected.value = mode
  try {
    window.localStorage.setItem(key, mode)
  } catch {
    // The in-memory choice still applies while storage is unavailable.
  }
}
