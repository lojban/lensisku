<template>
  <div ref="contentRef" :key="contentKey" class="mathjax-content break-words" />
</template>

<script setup lang="ts">
import { entryPath } from '@/utils/entryPath'
import { useLocalePath } from '@/composables/useLocalePath'
import { Marked } from 'marked'
import { escapeHtmlText, escapeMarkdownAngles, sanitizeHtml } from '@/utils/sanitizeHtml'
import type { RendererObject, TokenizerAndRendererExtension } from 'marked'
import { ref, onMounted, watch, nextTick, onBeforeUnmount } from 'vue'

const localePath = useLocalePath()
const props = defineProps({
  content: {
    type: String,
    required: true,
  },
  enableMarkdown: {
    type: Boolean,
    default: false,
  },
  /** Preserve extra blank lines as visible breaks when the content format needs them. */
  preserveMultipleEmptyLines: {
    type: Boolean,
    default: true,
  },
  /** Keep LaTeX-like text literal for Markdown surfaces such as native wiki pages. */
  enableMath: {
    type: Boolean,
    default: true,
  },
  sourceTag: { type: String, default: '' },
  sourceLangId: { type: Number, default: 1 },
  langId: {
    type: String,
    default: '',
  },
  username: {
    type: String,
    default: '',
  },
  searchTerm: {
    type: String,
    default: '',
  },
  curlyLinkClass: {
    type: String,
    default: 'text-blue-600 hover:text-blue-800', // Default link styling
  },
  /** `{valsi}` → /valsi/ links. Disable in assistant chat so `$x_{1}$` is not parsed as `{1}`. */
  enableCurlyLinks: {
    type: Boolean,
    default: true,
  },
  /** Wiki bodies keep a small HTML allowlist. Dictionary prose escapes every `<`. */
  allowRawHtml: {
    type: Boolean,
    default: false,
  },
  /** Render the line-break markers stored in comment Markdown. */
  allowBreakTags: {
    type: Boolean,
    default: false,
  },
})
const emit = defineEmits<{ rendered: [] }>()

const contentRef = ref(null)
const contentKey = ref(0)
let observer = null
const renderQueue = new Set()
let isProcessingQueue = false
let renderQueued = false

const processRenderQueue = async () => {
  if (isProcessingQueue || renderQueue.size === 0) return

  isProcessingQueue = true
  try {
    const BATCH_SIZE = 3
    const elements = Array.from(renderQueue)

    for (let i = 0; i < elements.length; i += BATCH_SIZE) {
      const batch = elements.slice(i, i + BATCH_SIZE)
      if (window.MathJax?.typesetPromise) {
        await window.MathJax.typesetPromise(batch)
        batch.forEach((el) => renderQueue.delete(el))
      }
      if (i + BATCH_SIZE < elements.length) {
        await new Promise((resolve) => setTimeout(resolve, 50))
      }
    }
  } finally {
    isProcessingQueue = false
    if (renderQueue.size > 0) {
      processRenderQueue()
    }
  }
}

const queueForRendering = (element) => {
  if (!element || renderQueue.has(element)) return
  renderQueue.add(element)
  if (!isProcessingQueue) {
    processRenderQueue()
  }
}

/** Normalize link anchor text: fix "https\_\_" or "https__" in markdown (serializer escape bug) */
function normalizeLinkAnchors(text) {
  if (!text || typeof text !== 'string') return text
  return text.replace(/(https?:)(\\_){2}/g, '$1//').replace(/(https?)__(?=[^\s\]])/g, '$1://')
}

const MATH_PLACEHOLDER = (i) => `MJXPH${i}MJXEND`

const markdownBreakTag: TokenizerAndRendererExtension = {
  name: 'markdownBreakTag',
  level: 'inline',
  start(src) {
    return src.indexOf('&lt;br')
  },
  tokenizer(src) {
    const match = /^&lt;br[ \t]*\/?(?:>|&gt;)/.exec(src)
    if (match) return { type: 'markdownBreakTag', raw: match[0] }
  },
  renderer() {
    return '<br>'
  },
}

/**
 * Replace TeX math spans with placeholders so marked (curly links, emphasis, etc.)
 * does not treat `{...}` inside `$x_{(n+1)}$` as valsi links.
 */
function protectMathForMarkdown(text) {
  if (!text || typeof text !== 'string') return { text, parts: [] }
  const parts = []
  let out = ''
  let i = 0
  while (i < text.length) {
    if (text.startsWith('$$', i)) {
      const j = text.indexOf('$$', i + 2)
      if (j !== -1) {
        parts.push(text.slice(i, j + 2))
        out += MATH_PLACEHOLDER(parts.length - 1)
        i = j + 2
        continue
      }
    }
    if (text.startsWith('\\[', i)) {
      const j = text.indexOf('\\]', i + 2)
      if (j !== -1) {
        parts.push(text.slice(i, j + 2))
        out += MATH_PLACEHOLDER(parts.length - 1)
        i = j + 2
        continue
      }
    }
    if (text.startsWith('\\(', i)) {
      const j = text.indexOf('\\)', i + 2)
      if (j !== -1) {
        parts.push(text.slice(i, j + 2))
        out += MATH_PLACEHOLDER(parts.length - 1)
        i = j + 2
        continue
      }
    }
    if (text[i] === '$' && text[i + 1] !== '$') {
      const j = text.indexOf('$', i + 1)
      if (j !== -1) {
        parts.push(text.slice(i, j + 1))
        out += MATH_PLACEHOLDER(parts.length - 1)
        i = j + 1
        continue
      }
    }
    out += text[i]
    i += 1
  }
  return { text: out, parts }
}

function restoreMathAfterMarkdown(html, parts) {
  if (!parts.length || !html) return html
  return html.replace(/MJXPH(\d+)MJXEND/g, (_, n) => {
    const idx = Number(n)
    return escapeHtmlText(parts[idx] ?? '')
  })
}

/**
 * Marked intentionally leaves raw HTML blocks alone. Imported MediaWiki tables
 * often contain Markdown in their <td>/<th> text, so render those cell contents
 * as inline Markdown while preserving the surrounding table HTML.
 */
async function renderMarkdownInHtmlTableCells(markdown, parser) {
  const tablePattern = /<table\b[\s\S]*?<\/table\s*>/gi
  let output = ''
  let sourceIndex = 0
  let tableMatch

  while ((tableMatch = tablePattern.exec(markdown)) !== null) {
    output += markdown.slice(sourceIndex, tableMatch.index)
    const table = tableMatch[0]
    const cellPattern = /<(td|th)\b([^>]*)>([\s\S]*?)<\/\1\s*>/gi
    let renderedTable = ''
    let cellIndex = 0
    let cellMatch

    while ((cellMatch = cellPattern.exec(table)) !== null) {
      renderedTable += table.slice(cellIndex, cellMatch.index)
      const cellContent = await parser.parseInline(cellMatch[3])
      renderedTable += `<${cellMatch[1]}${cellMatch[2]}>${cellContent}</${cellMatch[1]}>`
      cellIndex = cellMatch.index + cellMatch[0].length
    }

    output += renderedTable + table.slice(cellIndex)
    sourceIndex = tableMatch.index + table.length
  }

  return output + markdown.slice(sourceIndex)
}

const renderContent = async () => {
  if (!contentRef.value || !props.content) return

  let finalContent = props.content

  if (props.enableMarkdown) {
    finalContent = normalizeLinkAnchors(finalContent)

    if (props.preserveMultipleEmptyLines) {
      // Some Markdown surfaces use extra blank lines as intentional spacing.
      // Wiki content follows standard Markdown whitespace behavior instead.
      finalContent = finalContent.replace(/\n{3,}/g, (match) => {
        return '\n\n' + '<br>'.repeat(match.length - 2) + '\n\n'
      })
    } else {
      finalContent = finalContent.replace(/\n{3,}/g, '\n\n')
    }

    const { text: mdInput, parts: mathParts } = props.enableMath
      ? protectMathForMarkdown(finalContent)
      : { text: finalContent, parts: [] }
    finalContent = escapeMarkdownAngles(mdInput, props.allowRawHtml)

    const extensions: TokenizerAndRendererExtension[] = props.enableCurlyLinks
      ? [
          {
            name: 'curlyLink',
            level: 'inline',
            start(src) {
              return src.indexOf('{')
            },
            tokenizer(src) {
              const rule = /^{([^}]+)}/
              const match = rule.exec(src)
              if (!match) return
              const inner = match[1].trim()
              // LaTeX subscripts like $x_{1}$ — do not treat as /valsi/ link
              if (/^\d+$/.test(inner)) return
              return {
                type: 'curlyLink',
                raw: match[0],
                text: inner,
                href: inner,
              }
            },
            renderer(token) {
              const url = new URL(
                localePath(entryPath(token.href, props.sourceTag)),
                window.location.origin
              )
              if (!props.sourceTag && props.sourceLangId && props.sourceLangId !== 1) {
                url.searchParams.set('source_langid', String(props.sourceLangId))
              }
              if (props.langId) url.searchParams.set('langid', props.langId)
              if (props.username) url.searchParams.set('username', props.username)
              return `<a
                    href="${url.toString()}" class="${props.curlyLinkClass} hover:underline inline curly-quotes">${token.text}</a>`
            },
          },
        ]
      : []
    if (props.allowBreakTags) extensions.push(markdownBreakTag)

    const renderer = {
      link(href, title, text) {
        if (href?.href?.startsWith('/valsi/')) {
          const word = href.href.split('/valsi/')[1]
          const url = new URL(`/valsi/${word.replace(/ /g, '_')}`, window.location.origin)
          if (props.langId) url.searchParams.set('langid', props.langId)
          if (props.username) url.searchParams.set('username', props.username)
          return `<a
                        href="${url.toString()}"
                        class="text-blue-600 hover:text-blue-800 hover:underline inline">
                        ${text ?? href.text}
                    </a>`
        }
        return `<a href="${href.href}" title="${href.title || ''}" class="text-blue-600 hover:text-blue-800 hover:underline">${href.text}</a>`
      },
    }

    const mdParser = new Marked()
    mdParser.use({ extensions, renderer: renderer as RendererObject })
    finalContent = await renderMarkdownInHtmlTableCells(finalContent, mdParser)
    const parsed = mdParser.parse(finalContent)
    finalContent = typeof parsed === 'string' ? parsed : await parsed
    finalContent = restoreMathAfterMarkdown(finalContent, mathParts)
    if (!props.preserveMultipleEmptyLines) {
      // Empty Markdown paragraphs can otherwise render as visible blank blocks
      // such as <p><br><br></p> when imported content contains stray breaks.
      finalContent = finalContent.replace(/<p>(?:\s*<br\s*\/?>\s*)+<\/p>/gi, '')
    }
  }

  if (!props.enableMarkdown && finalContent) {
    finalContent = escapeHtmlText(finalContent)
  }

  // Apply highlighting if searchTerm is provided
  if (props.searchTerm && finalContent) {
    const escapedSearchTerm = props.searchTerm.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    const regex = new RegExp(`(${escapedSearchTerm})`, 'gi')
    finalContent = finalContent.replace(regex, '<mark>$1</mark>')
  }

  // Handle newlines if markdown is not enabled (AFTER highlighting)
  if (!props.enableMarkdown && finalContent) {
    finalContent = finalContent.replace(/\n/g, '<br>')
  }

  contentRef.value.innerHTML = sanitizeHtml(finalContent)
  emit('rendered')

  if (props.enableMarkdown) {
    contentRef.value.querySelectorAll('table').forEach((table) => {
      if (table.parentElement?.classList?.contains('mathjax-table-wrap')) return
      const wrap = document.createElement('div')
      wrap.className = 'mathjax-table-wrap'
      table.parentNode.insertBefore(wrap, table)
      wrap.appendChild(table)
    })
  }

  if (
    props.enableMath &&
    (finalContent.includes('$') || finalContent.includes('\\[') || finalContent.includes('\\('))
  ) {
    queueForRendering(contentRef.value)
  }
}

onMounted(() => {
  observer = new IntersectionObserver(
    (entries) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting && !renderQueued) {
          renderQueued = true
          renderContent()
        }
      })
    },
    { rootMargin: '50px', threshold: 0 }
  )

  if (contentRef.value) {
    observer.observe(contentRef.value)
  }
})

watch(
  [() => props.content, () => props.sourceLangId, () => props.sourceTag],
  () => {
    contentKey.value++
    renderQueued = false
    nextTick(() => {
      if (contentRef.value && observer) {
        observer.observe(contentRef.value)
      }
    })
  },
  { immediate: true }
)

onBeforeUnmount(() => {
  if (observer) {
    observer.disconnect()
  }
  if (contentRef.value) {
    renderQueue.delete(contentRef.value)
  }
})
</script>

<style scoped>
.mathjax-content {
  min-height: 1em;
  overflow-wrap: anywhere;
}

:deep(.MathJax) {
  margin: 0.25em 0;
}

.mathjax-content {
  @apply inline;
}

/* Force long text (e.g. valsi) inside links to break by character.
   inline-block + max-width so the link has a width; then word-break wraps the text. */
.mathjax-content :deep(a) {
  display: inline-block !important;
  max-width: 100% !important;
  overflow-wrap: anywhere !important;
  word-break: break-word !important;
}

:deep(p) {
  @apply inline;
}

/* Two consecutive <p> blocks: force block display so they stack vertically */
:deep(p + p),
:deep(p:has(+ p)) {
  display: block !important;
}

.mathjax-content :deep(> *) {
  @apply inline;
}

/* Override for blockquotes */

:deep(blockquote:has(+ blockquote)) {
  @apply mt-2 mb-0;
}

/* Remove margins between consecutive blockquotes */
:deep(blockquote + blockquote) {
  @apply mt-0 mb-0;
}

:deep(blockquote:not(:has(+ blockquote))) {
  @apply mb-2;
}

:deep(blockquote) {
  @apply mt-2;
}

:deep(blockquote p) {
  @apply block;
}

/* Ensure headings override inline styles and retain block + size */
.mathjax-content :deep(> h1),
.mathjax-content :deep(> h2),
.mathjax-content :deep(> h3),
.mathjax-content :deep(> h4),
.mathjax-content :deep(> h5),
.mathjax-content :deep(> h6) {
  display: block !important;
  font-weight: 600 !important;
  margin-top: 0.75em !important;
  margin-bottom: 0.25em !important;
  line-height: 1.4 !important;
}

.mathjax-content :deep(> h1) {
  font-size: 1.5em !important;
}
.mathjax-content :deep(> h2) {
  font-size: 1.3em !important;
}
.mathjax-content :deep(> h3) {
  font-size: 1.15em !important;
}
.mathjax-content :deep(> h4),
.mathjax-content :deep(> h5),
.mathjax-content :deep(> h6) {
  font-size: 1em !important;
}

/* Ensure blockquote overrides inline styles */
.mathjax-content :deep(> blockquote) {
  display: block !important;
}

.mathjax-content :deep(> blockquote > *) {
  display: block !important;
}

/* Pipe tables: scroll wide content; root `inline` rule would break layout without wrapper */
.mathjax-content :deep(.mathjax-table-wrap) {
  display: block;
  max-width: 100%;
  overflow-x: auto;
  -webkit-overflow-scrolling: touch;
  margin: 0.5rem 0;
}

.mathjax-content :deep(.mathjax-table-wrap table) {
  display: table !important;
  width: max-content;
  min-width: min(100%, 28rem);
  max-width: none;
  border-collapse: collapse;
  font-size: 0.95em;
}

.mathjax-content :deep(> table) {
  display: table !important;
  width: 100%;
  max-width: 100%;
  border-collapse: collapse;
  margin: 0.5rem 0;
  font-size: 0.95em;
}

.mathjax-content :deep(table caption) {
  caption-side: top;
  text-align: center;
  font-weight: 600;
  padding: 0.35rem 0.25rem;
}

.mathjax-content :deep(table th),
.mathjax-content :deep(table td) {
  border: 1px solid rgb(229 231 235);
  padding: 0.25rem 0.5rem;
  vertical-align: top;
  text-align: left;
  min-width: 7.5rem;
}

.mathjax-content :deep(table th) {
  font-weight: 600;
  background-color: rgb(243 244 246);
}

:deep(.curly-quotes::before) {
  content: '«';
  display: inline-block;
  margin-right: 0.2em;
}

:deep(.curly-quotes::after) {
  content: '»';
  display: inline-block;
  margin-left: 0.2em;
}
</style>
