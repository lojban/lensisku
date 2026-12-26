<template>
  <div class="message-input relative surface-comment-form !m-0 rounded-xl p-2 shadow-sm">
    <form class="flex items-end gap-2" @submit.prevent="handleSubmit">
      <!-- Message input -->
      <div class="min-w-0 flex-1 relative">
        <Textarea
          ref="textareaRef"
          v-model="messageText"
          :placeholder="placeholder || t('messaging.write')"
          :aria-label="t('messaging.write')"
          :disabled="disabled"
          rows="1"
          :maxlength="2000"
          class="textarea-field !min-h-11 resize-none block !pr-3"
          @input="handleInput"
          @keydown="handleKeydown"
          @focus="handleFocus"
          @blur="handleBlur"
        />

        <!-- Character count for long messages -->
        <div v-if="messageText.length > 100" class="text-right text-xs text-gray-400">
          {{ messageText.length }}/2000
        </div>
      </div>

      <!-- Send button -->
      <Button
        variant="primary"
        type="submit"
        :disabled="!canSend || isSending"
        :title="t('messaging.send')"
        :aria-label="t('messaging.send')"
        class="!min-w-11 !px-3 !h-11"
      >
        <span
          v-if="isSending"
          class="inline-block h-4 w-4 animate-spin rounded-full border-b-2 border-current"
          aria-hidden="true"
        />
        <Send v-else class="h-4 w-4" />
      </Button>
    </form>

    <p
      v-if="failed"
      role="alert"
      class="absolute inset-x-0 bottom-full mb-2 rounded-lg bg-red-50 px-3 py-2 text-sm text-red-800 shadow-sm"
    >
      {{ t('messaging.failed') }}
    </p>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
import { Button, Textarea } from '@packages/ui'
import { submitsMessage } from '@/utils/chat'
import {
  watch,
  ref,
  computed,
  nextTick,
  onMounted,
  onUnmounted,
  type ComponentPublicInstance,
} from 'vue'
import { Send } from '@lucide/vue'
import { sendMessage } from '@/services/messaging/messagingApi'
import { utf8ToBase64, generateNonce } from '@/utils/crypto'
import type { Message, SendMessageRequest } from '@/types/messaging'

interface Props {
  threadId: number
  disabled?: boolean
  placeholder?: string
}

const props = withDefaults(defineProps<Props>(), {
  disabled: false,
  placeholder: '',
})

const emit = defineEmits<{
  'message-sent': [message: Message]
  'typing-start': []
  'typing-stop': []
}>()

type TextareaInstance = ComponentPublicInstance & { focus: () => void; blur: () => void }

// Reactive state
const messageText = ref('')
const isSending = ref(false)
const textareaRef = ref<TextareaInstance | null>(null)
const failed = ref(false)
let revision = 0
watch(
  messageText,
  () => {
    revision++
  },
  { flush: 'sync' }
)
const typingTimeout = ref<number>()

// Computed properties
const canSend = computed(() => {
  return messageText.value.trim().length > 0 && !props.disabled && !isSending.value
})

// Methods
const handleSubmit = async () => {
  if (!canSend.value) return

  const content = messageText.value.trim()
  if (!content) return

  failed.value = false
  const submitted = revision
  isSending.value = true

  try {
    const request: SendMessageRequest = {
      thread_id: props.threadId,
      message_type: 'text',
      encrypted_content: utf8ToBase64(content),
      content_nonce: generateNonce(),
    }

    const response = await sendMessage(request)

    if (submitted === revision) {
      messageText.value = ''
      await nextTick()
      resizeTextarea()
    }
    // Emit the sent message
    emit('message-sent', response)
  } catch {
    failed.value = true
  } finally {
    isSending.value = false
  }
}

const handleInput = () => {
  resizeTextarea()

  // Emit typing events
  emit('typing-start')

  // Clear existing timeout
  if (typingTimeout.value) {
    clearTimeout(typingTimeout.value)
  }

  // Set new timeout to stop typing after 1 second of inactivity
  typingTimeout.value = setTimeout(() => {
    emit('typing-stop')
  }, 1000)
}

const handleKeydown = (event: KeyboardEvent) => {
  if (submitsMessage(event)) {
    event.preventDefault()
    handleSubmit()
  }
}

const handleFocus = () => {
  resizeTextarea()
}

const handleBlur = () => {
  emit('typing-stop')
}

const resizeTextarea = () => {
  if (!textareaRef.value) return

  const textarea = textareaRef.value?.$el as HTMLTextAreaElement | undefined
  if (!textarea) return

  textarea.style.height = 'auto'

  // Calculate new height (max 5 rows)
  const maxHeight = parseInt(getComputedStyle(textarea).lineHeight) * 5
  const newHeight = Math.min(textarea.scrollHeight, maxHeight)

  textarea.style.height = `${newHeight}px`
}

const stopTyping = () => {
  if (typingTimeout.value) {
    clearTimeout(typingTimeout.value)
  }
  emit('typing-stop')
}

// Lifecycle
onMounted(() => {
  // Auto-resize textarea on mount
  nextTick(() => {
    resizeTextarea()
  })
})

onUnmounted(() => {
  stopTyping()
})

// Expose methods for parent component
defineExpose({
  focus: () => textareaRef.value?.focus(),
  blur: () => textareaRef.value?.blur(),
  clear: () => {
    messageText.value = ''
    resizeTextarea()
  },
})
</script>

<style scoped>
/* Custom scrollbar for textarea */
textarea {
  scrollbar-width: thin;
  scrollbar-color: #e5e7eb #f9fafb;
}

textarea::-webkit-scrollbar {
  width: 4px;
}

textarea::-webkit-scrollbar-track {
  background: #f9fafb;
}

textarea::-webkit-scrollbar-thumb {
  background-color: #e5e7eb;
  border-radius: 2px;
}

textarea::-webkit-scrollbar-thumb:hover {
  background-color: #d1d5db;
}
</style>
