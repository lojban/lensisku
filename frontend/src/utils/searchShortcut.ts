export type SearchShortcut = 'off' | 's' | '/' | 'primary' | 'custom'

export function readShortcut(raw: string | null): { mode: SearchShortcut; letter: string } {
  const fallback = { mode: 'off' as const, letter: 's' }
  if (!raw) return fallback
  try {
    const { version, mode, letter } = JSON.parse(raw)
    if (
      version === 1 &&
      ['off', 's', '/', 'primary', 'custom'].includes(mode) &&
      typeof letter === 'string' &&
      /^[a-z]$/.test(letter)
    )
      return { mode, letter }
  } catch {
    // Invalid preferences leave browser shortcuts alone.
  }
  return fallback
}

export function matchesSearchShortcut(
  event: Pick<
    KeyboardEvent,
    | 'key'
    | 'ctrlKey'
    | 'metaKey'
    | 'shiftKey'
    | 'altKey'
    | 'repeat'
    | 'isComposing'
    | 'defaultPrevented'
  >,
  mode: SearchShortcut,
  letter: string,
  mac: boolean
) {
  if (event.defaultPrevented || event.repeat || event.isComposing || mode === 'off') return false
  const key = event.key.toLowerCase()
  if (mode === 'primary' || mode === 'custom') {
    const primary = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey
    return (
      primary &&
      !event.altKey &&
      event.shiftKey === (mode === 'custom') &&
      key === (mode === 'custom' ? letter : 'k')
    )
  }
  return !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey && key === mode
}
