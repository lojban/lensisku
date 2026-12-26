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
