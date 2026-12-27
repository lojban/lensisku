export const importByteLimit = 2 * 1024 * 1024

type Counts = { success_count: number; error_count: number }
type ImportEvent =
  | { type: 'client_id'; client_id: string }
  | { type: 'start'; total: number }
  | ({ type: 'progress'; success: boolean; current: number; word?: string } & Counts)
  | ({ type: 'complete'; success: boolean; client_id: string; total_processed: number } & Counts)
  | { type: 'error'; error: string }

function count(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0
}

function parseEvent(line: string): ImportEvent {
  const item = JSON.parse(line) as Record<string, unknown>
  if (item.type === 'error')
    return { type: 'error', error: item.error === 'cancelled' ? 'cancelled' : 'failed' }
  if (item.type === 'start' && count(item.total)) return { type: 'start', total: item.total }
  const id = typeof item.client_id === 'string' ? item.client_id.trim() : ''
  if (item.type === 'client_id' && id) return { type: 'client_id', client_id: id }
  const { success_count, error_count, success } = item
  if (count(success_count) && count(error_count) && typeof success === 'boolean') {
    const counts = { success_count, error_count, success }
    if (item.type === 'progress' && count(item.current))
      return {
        type: 'progress',
        ...counts,
        current: item.current,
        word: typeof item.word === 'string' ? item.word : undefined,
      }
    if (
      item.type === 'complete' &&
      id &&
      count(item.total_processed) &&
      item.total_processed === success_count + error_count &&
      success === (error_count === 0)
    )
      return { type: 'complete', ...counts, client_id: id, total_processed: item.total_processed }
  }
  throw new TypeError()
}

// Actix sends one JSON object per SSE data line. A network read may split
// a UTF-8 character, a CRLF delimiter, or contain several events.
export async function* importEvents(body: ReadableStream<Uint8Array>): AsyncGenerator<ImportEvent> {
  const reader = body.getReader()
  const decoder = new TextDecoder('utf-8', { fatal: true })
  let pending = ''
  try {
    while (true) {
      const { value, done } = await reader.read()
      if (done) return
      const lines = (pending + decoder.decode(value, { stream: true })).split('\n')
      pending = lines.pop() ?? ''
      if (pending.length > importByteLimit) throw new RangeError()
      for (const line of lines) {
        if (!line.startsWith('data:')) continue
        if (line.length > importByteLimit) throw new RangeError()
        const event = parseEvent(line.slice(5).trim())
        yield event
        if (event.type === 'error' || event.type === 'complete') return
      }
    }
  } finally {
    await reader.cancel().catch(() => {})
    reader.releaseLock()
  }
}
