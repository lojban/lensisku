/** Keep the UI locale separate from the dictionary source tag. */
export function entryPath(word: string, tag?: string) {
  const language = tag ? encodeURIComponent(tag) + '/' : ''
  return '/valsi/' + language + encodeURIComponent(word.replace(/ /g, '_'))
}
