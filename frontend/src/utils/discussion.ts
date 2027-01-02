import type { LocationQuery } from 'vue-router'

function discussionId(value: LocationQuery[string]) {
  if (typeof value !== 'string' || !/^[1-9]\d{0,9}$/.test(value)) return 0
  const id = Number(value)
  return id <= 2147483647 ? id : 0
}

export function discussionProps({ query }: { query: LocationQuery }) {
  return {
    valsiId: discussionId(query.valsi_id),
    natlangWordId: discussionId(query.natlang_word_id),
    definitionId: discussionId(query.definition_id),
    collectionId: discussionId(query.collection_id),
    commentId: discussionId(query.comment_id),
    threadId: discussionId(query.thread_id),
    scrollTo: discussionId(query.scroll_to),
  }
}

export function hasThreadScope(props: ReturnType<typeof discussionProps>) {
  return Boolean(
    props.valsiId ||
    props.natlangWordId ||
    props.definitionId ||
    props.collectionId ||
    props.commentId ||
    props.threadId
  )
}

// A comment-only link loses its thread scope if we simply clear comment_id.
export function waveRootQuery(
  query: LocationQuery,
  target: { thread_id: number; parent_id?: number | null } | undefined,
  page: number
) {
  if (!target?.thread_id || (!target.parent_id && page === 1)) return
  const root: LocationQuery = { ...query, thread_id: String(target.thread_id) }
  delete root.comment_id
  delete root.scroll_to
  delete root.reply_to
  return root
}

type ThreadPage = {
  free_discussion_subject?: string | null
  comments: Array<{
    parent_id?: number | null
    valsi_id?: number
    definition_id?: number
    definition_link_id?: number
    collection_id?: number
    subject?: string
    content?: { type: string; data?: string }[]
  }>
}

export function freeDiscussionSubject(page: ThreadPage) {
  // A null from the server is authoritative, including for profile and language threads.
  if (page.free_discussion_subject !== undefined)
    return page.free_discussion_subject?.trim() ?? null
  // While the API rolls out, use only a visible opening post with no linked context.
  const root = page.comments.find((comment) => !comment.parent_id)
  if (!root || root.valsi_id || root.definition_id || root.definition_link_id || root.collection_id)
    return null
  return (
    root.subject?.trim() || root.content?.find((part) => part.type === 'header')?.data?.trim() || ''
  )
}
