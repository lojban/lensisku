<template>
  <div
    :class="[
      'surface-comment-form comment-item',
      disableBorder ? 'surface-comment-form--borderless' : null,
    ]"
  >
    <div v-if="optionalTitle && !showSubjectField" class="mb-2 flex items-center px-3 pt-3 text-sm">
      <button type="button" class="text-blue-700 hover:underline" @click="revealTitle">
        {{ t('creation.addTitle') }}
      </button>
    </div>
    <div class="border-b border-gray-100 last:border-0">
      <form :id="formId" @submit.prevent="handleSubmit">
        <div v-if="showSubjectField || (!isReply && !optionalTitle)" class="mb-2 px-3 pt-3">
          <div class="flex justify-between items-center">
            <Input
              ref="subjectInputRef"
              v-model="form.subject"
              type="text"
              :placeholder="t('components.commentForm.subjectPlaceholder')"
              :size="compact ? 'sm' : 'md'"
              :input-class="
                compact
                  ? ''
                  : 'input-field w-full text-lg bg-transparent placeholder-gray-500 focus:outline-none'
              "
            />
            <Button
              v-if="isReply"
              variant="neutral"
              type="button"
              class="ml-2 text-sm text-gray-500 hover:text-gray-700 focus:outline-none"
              @click="showSubjectField = false"
            >
              {{ t('components.commentForm.hideSubject') }}
            </Button>
          </div>
        </div>

        <div v-if="rawMode" class="milkdown">
          <div class="milkdown-top-bar">
            <div class="top-bar-inner">
              <button
                type="button"
                class="top-bar-item active"
                :aria-label="t('components.editorToolbar.visual')"
                @pointerdown.prevent="toggleRawMode"
              >
                <SourceToolbarIcon />
              </button>
            </div>
            <Button
              v-if="!hideSubmit"
              variant="toolbar"
              type="submit"
              :loading="isSubmitting"
              :disabled="submitDisabled"
              class="milkdown-top-bar-action inline-flex items-center text-sm"
            >
              {{ submitButtonText }}
            </Button>
          </div>
        </div>
        <textarea v-if="rawMode" v-model="markdown" class="comment-source" />
        <div v-else ref="editor" class="milkdown-editor z-index-1" />
        <Teleport v-if="!rawMode && !hideSubmit && submitBar" :to="submitBar">
          <Button
            variant="toolbar"
            type="submit"
            :loading="isSubmitting"
            :disabled="submitDisabled"
            class="milkdown-top-bar-action inline-flex items-center text-sm"
          >
            {{ submitButtonText }}
          </Button>
        </Teleport>
      </form>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Button, Input } from '@packages/ui'
import { Crepe } from '@milkdown/crepe'
import { editorViewCtx } from '@milkdown/core'
import { commentParts } from '@/utils/commentMarkdown'
import { ref, computed, watch, onMounted, onUnmounted, nextTick } from 'vue'
import { insert } from '@milkdown/utils'
import '@milkdown/crepe/theme/common/style.css'
import '@milkdown/crepe/theme/frame.css'
import { useI18n } from 'vue-i18n'

import { useError } from '@/composables/useError'
import {
  addSourceToolbarItem,
  attachTopBarToggle,
  crepeToolbarFeatures,
  placeHeadingLast,
  SourceToolbarIcon,
} from '@/utils/crepeToolbar'

const { t } = useI18n()
const { showError } = useError()

// Payload size limit (5MB)
const MAX_PAYLOAD_SIZE = 5 * 1024 * 1024

const editor = ref(null)
const rawMode = ref(false)
const submitBar = ref<HTMLElement | null>(null)
let crepe = null
/** Cleanup for Space-exits-link keydown listener (remove on unmount). */
let spaceExitLinkCleanup = null
let topBarToggleCleanup = null

onMounted(() => {
  void mountCrepe()
})

// Markdown parsers discard trailing blank lines. Give the reply its own editable paragraph.
function focusAfterQuote(view) {
  const { state } = view
  const tr = state.tr.insert(state.doc.content.size, state.schema.nodes.paragraph.create())
  view.dispatch(tr.setSelection(state.selection.constructor.atEnd(tr.doc)).scrollIntoView())
  view.focus()
}

async function mountCrepe() {
  await nextTick()
  if (rawMode.value || !editor.value) return
  crepe = new Crepe({
    root: editor.value,
    defaultValue: markdown.value || props.initialValues.content || '',
    features: crepeToolbarFeatures,
    featureConfigs: {
      [Crepe.Feature.TopBar]: {
        buildTopBar: (builder) => {
          placeHeadingLast(builder)
          addSourceToolbarItem(builder, () => {
            queueMicrotask(() => {
              void toggleRawMode()
            })
          })
        },
      },
      [Crepe.Feature.ImageBlock]: {
        onUpload: async (file: File) => {
          // Convert file to base64
          const reader = new FileReader()
          reader.readAsDataURL(file)
          const dataUrl = await new Promise<string>((resolve, reject) => {
            reader.onload = () => resolve(reader.result as string)
            reader.onerror = () => reject(reader.error)
          })
          return dataUrl
        },
      },
    },
  })

  await crepe.create()
  if (rawMode.value) {
    crepe.destroy()
    crepe = null
    return
  }
  topBarToggleCleanup = attachTopBarToggle(editor.value, {
    expand: t('components.editorToolbar.expand'),
    collapse: t('components.editorToolbar.collapse'),
    raw: t('components.editorToolbar.raw'),
  })
  submitBar.value = editor.value.querySelector('.milkdown-top-bar-action-host')

  // When cursor is inside a link, Space or Tab should end the link and insert the character (not extend the anchor).
  crepe.editor.action((ctx) => {
    const view = ctx.get(editorViewCtx)
    if (!view?.dom) return
    if (props.isReply && view.state.doc.lastChild?.type.name === 'blockquote') {
      focusAfterQuote(view)
    } else if (props.autofocus) view.focus()
    const linkMarkType = view.state.schema.marks.link
    if (!linkMarkType) return
    const handler = (e) => {
      const key = e.key === ' ' ? ' ' : e.key === 'Tab' ? '\t' : null
      if (key === null) return
      const { state } = view
      const { $from, empty } = state.selection
      const inLink = empty && $from.marks().some((m) => m.type === linkMarkType)
      if (!inLink) return
      e.preventDefault()
      e.stopPropagation()
      const tr = state.tr.removeStoredMark(linkMarkType).insertText(key, state.selection.from)
      view.dispatch(tr)
    }
    view.dom.addEventListener('keydown', handler, true)
    spaceExitLinkCleanup = () => {
      view.dom.removeEventListener('keydown', handler, true)
      spaceExitLinkCleanup = null
    }
  })

  const updateFormContent = () => {
    if (!crepe) return
    markdown.value = crepe.getMarkdown()
  }

  // Update content ref on change
  crepe.on((listener) => {
    listener.markdownUpdated(updateFormContent)
  })
}

function releaseCrepe() {
  submitBar.value = null
  if (typeof topBarToggleCleanup === 'function') {
    topBarToggleCleanup()
    topBarToggleCleanup = null
  }
  if (typeof spaceExitLinkCleanup === 'function') spaceExitLinkCleanup()
  if (crepe) {
    const instance = crepe
    crepe = null
    instance.destroy()
  }
}

async function toggleRawMode() {
  if (!rawMode.value) {
    if (crepe) markdown.value = crepe.getMarkdown()
    submitBar.value = null
    await nextTick()
    releaseCrepe()
    rawMode.value = true
    return
  }
  rawMode.value = false
  await mountCrepe()
}

onUnmounted(() => {
  releaseCrepe()
})

const props = defineProps({
  formId: { type: String, default: undefined },
  autofocus: { type: Boolean, default: false },
  hideSubmit: { type: Boolean, default: false },
  compact: Boolean,
  optionalTitle: { type: Boolean, default: false },
  requireBody: { type: Boolean, default: false },
  submitLabel: { type: String, default: '' },
  isSubmitting: {
    type: Boolean,
    default: false,
  },
  isReply: {
    type: Boolean,
    default: false,
  },
  /** Drop outer border/shadow (e.g. when nested in a sidebar chrome). */
  disableBorder: {
    type: Boolean,
    default: false,
  },
  initialValues: {
    type: Object,
    default: () => ({
      subject: '',
      content: '',
    }),
  },
})

const emit = defineEmits(['submit', 'cancel', 'draft-change'])

const textareaRef = ref(null)
const subjectInputRef = ref(null)
const showSubjectField = ref(
  (!props.isReply && !props.optionalTitle) || !!props.initialValues.subject
)
const form = ref({
  subject: props.initialValues.subject,
  content: props.initialValues.content,
})

const markdown = ref(
  typeof props.initialValues.content === 'string' ? props.initialValues.content : ''
)
const hasBody = computed(() => markdown.value.trim().length > 0)
const characterCount = computed(() => markdown.value.length)
watch([markdown, () => form.value.subject], () =>
  emit('draft-change', { subject: form.value.subject, markdown: markdown.value })
)

const submitButtonText = computed(() =>
  props.isSubmitting
    ? t('components.commentForm.posting')
    : props.submitLabel || t('components.commentForm.sendButton')
)
const submitDisabled = computed(
  () => props.isSubmitting || characterCount.value > 10280 || (props.requireBody && !hasBody.value)
)

const autoResize = async () => {
  await nextTick()
  const textarea = textareaRef.value
  if (textarea) {
    const lineHeight = parseInt(getComputedStyle(textarea).lineHeight)
    const maxHeight = lineHeight * 10 // 10 lines max

    textarea.style.height = 'auto'
    const contentHeight = textarea.scrollHeight

    textarea.style.height = `${Math.min(contentHeight, maxHeight)}px`
  }
}

watch(
  () => props.initialValues,
  (newValues) => {
    form.value = {
      subject: newValues.subject || '',
      content: newValues.content || '',
    }

    if (rawMode.value && newValues.content) {
      markdown.value = `${markdown.value}\n\n${newValues.content}`
    } else if (crepe && newValues.content) {
      crepe.editor.action(insert('\n\n' + newValues.content))
      if (props.isReply) crepe.editor.action((ctx) => focusAfterQuote(ctx.get(editorViewCtx)))
    }
  },
  { deep: true }
)

watch(() => form.value.content, autoResize)

const handleSubmit = () => {
  if (props.isSubmitting) return
  const draftMarkdown = crepe ? crepe.getMarkdown() : markdown.value
  markdown.value = draftMarkdown
  if (draftMarkdown.length > 10280 || (props.requireBody && !draftMarkdown.trim())) return
  const normalized = draftMarkdown
    .replace(/(https?:)(\\_){2}/g, '$1//')
    .replace(/(https?)__(?=[^\s\]])/g, '$1://')
    .replace(/<(https?:\/\/[^\s>]+)>/g, '[$1]($1)')
  const content = commentParts(normalized)
  if (!content.length && !form.value.subject.trim()) return
  const encoder = new TextEncoder()
  if (
    encoder.encode(form.value.subject).length + encoder.encode(JSON.stringify(content)).length >
    MAX_PAYLOAD_SIZE
  ) {
    showError('components.commentForm.errorTooLarge')
    return
  }
  emit('submit', { subject: form.value.subject.trim(), content })
}

async function revealTitle() {
  showSubjectField.value = true
  await nextTick()
  focusSubject()
}

const focusSubject = () => {
  subjectInputRef.value?.focus()
}

defineExpose({
  getDraft: () => ({
    subject: form.value.subject,
    markdown: crepe ? crepe.getMarkdown() : markdown.value,
  }),
  focusSubject,
})
</script>

<style scoped>
.milkdown-editor :deep(.milkdown .ProseMirror) {
  @apply p-2;
  min-height: calc(3lh + 1rem);
}

.milkdown-editor :deep(.milkdown .ProseMirror blockquote) {
  border-inline-start: 0;
  padding-left: 1rem;
}

.comment-source {
  display: block;
  width: 100%;
  margin: 0;
  border: 0;
  resize: vertical;
  @apply rounded-b-lg bg-transparent p-2 font-mono text-sm;
  min-height: calc(3lh + 1rem);
}
</style>
