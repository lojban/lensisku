// The comments API can HTML-escape the Markdown marker. Decode only a
// line-leading quote marker, leaving comparisons and other entities alone.
export function commentMarkdown(body: string) {
  return body.replace(/^&gt;(?=[ \t]|$)/gm, '>')
}

// The selection is rendered text. Escape Markdown syntax before inserting it as a quote.
export function quoteSelection(text: string): string {
  return (
    text
      .trim()
      .split(/\r?\n/)
      .map((line, index, lines) => {
        if (!line) return '>'
        const escaped = line.replace(/[\\`*_{}[\]()#+.!<>~|-]/g, '\\$&')
        return '> ' + escaped + (lines[index + 1] ? '  ' : '')
      })
      .join('\n') + '\n\n'
  )
}

export function commentParts(markdown: string) {
  const body = markdown.trim()
  if (!body) return []
  const heading = /^# ([^\n]+)(?:\n|$)/.exec(body)
  if (!heading) return [{ type: 'text', data: body }]
  const rest = body.slice(heading[0].length).trim()
  return [
    { type: 'header', data: heading[1].trim() },
    ...(rest ? [{ type: 'text', data: rest }] : []),
  ]
}
