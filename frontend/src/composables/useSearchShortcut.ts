import { computed, ref, watch, onMounted, onBeforeUnmount } from 'vue'
import { matchesSearchShortcut, readShortcut, type SearchShortcut } from '@/utils/searchShortcut'
import { isTypingInEditable } from '@/utils/isEditableTarget'

const mode = ref<SearchShortcut>('off')
const letter = ref('s')
const mac = ref(false)
const primary = computed(() => (mac.value ? '⌘' : 'Ctrl+'))
const shortcut = computed(() => {
  if (mode.value === 'off') return ''
  if (mode.value === 's' || mode.value === '/') return mode.value.toUpperCase()
  return (
    (mac.value ? 'Meta+' : 'Control+') +
    (mode.value === 'primary' ? 'K' : 'Shift+' + letter.value.toUpperCase())
  )
})
const hint = computed(() => shortcut.value.replace(/^(Meta|Control)\+/, primary.value))
const storageKey = 'lensisku.searchShortcut'

export function useSearchShortcut() {
  return { mode, letter, shortcut, hint, primary }
}

export function useGlobalSearchShortcut(openSearch: () => void) {
  onMounted(() => {
    mac.value = /Mac|iPhone|iPad/.test(navigator.platform)
    try {
      const saved = readShortcut(localStorage.getItem(storageKey))
      mode.value = saved.mode
      letter.value = saved.letter
    } catch {
      /* Storage is optional. */
    }
    window.addEventListener('keydown', onShortcut)
  })
  onBeforeUnmount(() => window.removeEventListener('keydown', onShortcut))
  watch([mode, letter], ([mode, letter]) => {
    try {
      localStorage.setItem(storageKey, JSON.stringify({ version: 1, mode, letter }))
    } catch {
      /* Session only. */
    }
  })
  function onShortcut(event: KeyboardEvent) {
    if (
      !matchesSearchShortcut(event, mode.value, letter.value, mac.value) ||
      isTypingInEditable(event) ||
      document.querySelector('dialog[open], [aria-modal="true"]:not([hidden])')
    )
      return
    event.preventDefault()
    openSearch()
  }
}
