// Signup issues only an access token. Remove older Web Storage coercions on read.
export function readRefreshToken(storage: Storage): string {
  const value = storage.getItem('refreshToken')
  if (value === 'undefined' || value === 'null') {
    storage.removeItem('refreshToken')
    return ''
  }
  return value ?? ''
}

export function storeRefreshToken(storage: Storage, value: string | undefined): void {
  if (value) storage.setItem('refreshToken', value)
  else storage.removeItem('refreshToken')
}
