import { exportFilename } from './exportFormat'

export function downloadExport(
  response: { data: Blob; headers: Record<string, unknown> },
  fallback: string
) {
  const anchor = document.createElement('a')
  anchor.download = exportFilename(response.headers['content-disposition'], fallback)
  const url = URL.createObjectURL(response.data)
  try {
    anchor.href = url
    document.body.appendChild(anchor)
    anchor.click()
  } finally {
    anchor.remove()
    setTimeout(() => URL.revokeObjectURL(url), 1000)
  }
}
