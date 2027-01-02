const common = ['image/png', 'image/jpeg', 'image/webp']
const formats = {
  image: [...common, 'image/gif'],
  profile: common,
  cover: [...common, 'image/svg+xml'],
}
type Target = keyof typeof formats

export function imageAccept(target: Target) {
  return [...formats[target], '.webp'].join(',')
}

export async function validateImageFile(file: File, target: Target) {
  if (file.size > 5 * 1024 * 1024) return 'profile.uploadError.tooLarge'
  // Some browsers provide no MIME type for WebP files dropped from disk.
  if (!file.type || file.type === 'application/octet-stream' || file.type === 'image/webp') {
    try {
      const header = new Uint8Array(await file.slice(0, 12).arrayBuffer())
      if (
        String.fromCharCode(...header.slice(0, 4)) !== 'RIFF' ||
        String.fromCharCode(...header.slice(8)) !== 'WEBP'
      )
        return 'profile.uploadError.invalidType'
      if (file.type !== 'image/webp') return new File([file], file.name, { type: 'image/webp' })
    } catch {
      return 'profile.uploadError.readError'
    }
  }
  return formats[target].includes(file.type) ? file : 'profile.uploadError.invalidType'
}
