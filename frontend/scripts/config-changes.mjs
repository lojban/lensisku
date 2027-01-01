import { readFileSync } from 'node:fs'

function contents(file) {
  try {
    return readFileSync(file, 'utf8')
  } catch (error) {
    if (error.code === 'ENOENT') return null
    throw error
  }
}

// File notifications can repeat during Vite startup without any edits.
export function configChanged(file) {
  let previous = contents(file)
  return () => {
    const current = contents(file)
    if (current === previous) return false
    previous = current
    return true
  }
}
