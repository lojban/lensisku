export const exportFormats = ['pdf', 'latex', 'xml', 'json', 'tsv'] as const
export type ExportFormat = (typeof exportFormats)[number]

export function exportFormat(value: string | undefined): ExportFormat {
  if (value === 'tex') return 'latex'
  return exportFormats.find((format) => format === value) ?? 'pdf'
}

export function exportExtension(format: ExportFormat) {
  return format === 'latex' ? 'tex' : format === 'tsv' ? 'zip' : format
}

// The configured export determines the file type, even if a proxy omits the header.
export function exportFilename(disposition: unknown, fallback: string) {
  if (typeof disposition !== 'string') return fallback
  const extended = disposition.match(/(?:^|;)\s*filename\*=utf-8'[^']*'([^;]+)/i)?.[1]
  const plain = disposition.match(/(?:^|;)\s*filename\s*=\s*(?:"([^"]+)"|([^";]+))/i)
  let name = plain?.[1] ?? plain?.[2]
  if (extended) {
    try {
      name = decodeURIComponent(extended)
    } catch {
      return fallback
    }
  }
  name = name?.trim()
  if (
    !name ||
    name.length > 220 ||
    /[\\/:"<>|?*\p{Cc}\p{Cf}]/u.test(name) ||
    name.startsWith('.') ||
    !name.toLowerCase().endsWith(fallback.slice(fallback.lastIndexOf('.')))
  )
    return fallback
  return name
}
