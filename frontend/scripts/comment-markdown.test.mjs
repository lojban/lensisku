import test from 'node:test'
import assert from 'node:assert/strict'
import { marked } from 'marked'
import { commentMarkdown, commentParts, quoteSelection } from '../src/utils/commentMarkdown.ts'

test('quoted lines and paragraphs stay in one body with a separate rich reply', () => {
  const draft = quoteSelection('Second\r\nThird\n\nFourth') + '**Reply**'
  assert.deepEqual(commentParts(draft), [{ type: 'text', data: draft }])
  const html = marked.parse(draft)
  assert.match(
    html,
    /<blockquote>\s*<p>Second<br>\s*Third<\/p>\s*<p>Fourth<\/p>\s*<\/blockquote>\s*<p><strong>Reply<\/strong><\/p>/
  )
})

test('literal formatting in a selection cannot add another quote level', () => {
  const html = marked.parse(quoteSelection('> **literal**'))
  assert.equal(html.match(/<blockquote>/g)?.length, 1)
  assert.match(html, /&gt; \*\*literal\*\*/)
})

test('a short reply has only a Markdown paragraph separator after the quote', () => {
  const [part] = commentParts(quoteSelection('Selected line') + 'ok')
  assert.equal(part.data, '> Selected line\n\nok')
  assert.equal(
    marked.parse(part.data),
    '<blockquote>\n<p>Selected line</p>\n</blockquote>\n<p>ok</p>\n'
  )
})

test('a heading does not absorb the following quote and reply', () => {
  assert.deepEqual(commentParts('# Title\n\n> Quote\n\nReply'), [
    { type: 'header', data: 'Title' },
    { type: 'text', data: '> Quote\n\nReply' },
  ])
})

test('escaped API markers render the same quote and reply as raw Markdown', () => {
  const body = '&gt; First\n&gt;\n&gt; Second\n\nok'
  assert.equal(marked.parse(commentMarkdown(body)), marked.parse('> First\n>\n> Second\n\nok'))
  assert.equal(commentMarkdown('> Selected\n\nok'), '> Selected\n\nok')
  const literal = 'x &gt; y\n&gt;= 0\n&lt;tag&gt;\n\n<br>\n\nend'
  assert.equal(commentMarkdown(literal), literal)
})
