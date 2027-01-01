import { readonly, ref, watchEffect } from 'vue'

const BUTTON_THEME_STORAGE_KEY = 'lensisku.buttonTheme'

export type ButtonThemeId = 'aqua' | 'flat'
const DEFAULT_BUTTON_THEME: ButtonThemeId = 'flat'
const BUTTON_THEMES: ReadonlySet<ButtonThemeId> = new Set(['aqua', 'flat'])

function isButtonThemeId(value: unknown): value is ButtonThemeId {
  return typeof value === 'string' && BUTTON_THEMES.has(value as ButtonThemeId)
}

function getStoredButtonTheme(): ButtonThemeId {
  if (typeof window === 'undefined') return DEFAULT_BUTTON_THEME
  try {
    const storedTheme = localStorage.getItem(BUTTON_THEME_STORAGE_KEY)
    if (isButtonThemeId(storedTheme)) return storedTheme
  } catch {
    /* ignore */
  }
  return DEFAULT_BUTTON_THEME
}

function persistButtonTheme(theme: ButtonThemeId): void {
  if (typeof window === 'undefined') return
  try {
    localStorage.setItem(BUTTON_THEME_STORAGE_KEY, theme)
  } catch {
    /* ignore */
  }
}

const buttonThemeRef = ref<ButtonThemeId>(DEFAULT_BUTTON_THEME)

export function useButtonTheme() {
  const initButtonTheme = () => {
    buttonThemeRef.value = getStoredButtonTheme()
  }

  const updateButtonTheme = (theme: ButtonThemeId) => {
    buttonThemeRef.value = theme
    persistButtonTheme(theme)
  }

  return {
    buttonTheme: readonly(buttonThemeRef),
    initButtonTheme,
    setButtonTheme: updateButtonTheme,
  }
}

// Include menus and dialogs teleported to body without persisting the route's theme.
export function useDocumentButtonTheme(isLingo: () => boolean) {
  const { buttonTheme, initButtonTheme } = useButtonTheme()
  initButtonTheme()
  watchEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.dataset.buttonTheme = isLingo() ? 'lingo' : buttonTheme.value
    }
  })
}
