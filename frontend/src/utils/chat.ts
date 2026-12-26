import type { Message } from '@/types/messaging'

export function mergeMessages(threadId: number, current: Message[], incoming: Message[]) {
  const rows = new Map<number, Message>()
  for (const message of [...current, ...incoming]) {
    if (message.thread_id === threadId) rows.set(message.message_id, message)
  }
  return [...rows.values()].sort((a, b) => a.message_id - b.message_id)
}

export function submitsMessage(event: KeyboardEvent) {
  return event.key === 'Enter' && !event.shiftKey && !event.isComposing && event.keyCode !== 229
}
