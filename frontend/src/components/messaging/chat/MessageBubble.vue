<template>
  <div
    class="message-bubble min-w-0 max-w-[90%] [overflow-wrap:anywhere]"
    :class="{ 'ml-auto': isFromSender, 'mr-auto': !isFromSender }"
  >
    <div class="relative rounded-lg shadow-sm !max-w-full" :class="bubbleClasses">
      <!-- Reply indicator -->
      <div
        v-if="message.reply_to_message_id"
        class="flex items-center gap-2 mb-1 text-xs opacity-70"
      >
        <Reply class="h-3 w-3" />
        <span>{{ t('messaging.reply') }}</span>
      </div>

      <!-- Message content -->
      <div class="whitespace-pre-wrap [overflow-wrap:anywhere]">
        <span>{{ getMessagePreview() }}</span>
      </div>

      <!-- Message metadata -->
      <div class="flex items-center justify-between mt-1 text-xs" :class="metadataClasses">
        <span>{{ formatTime(message.created_at) }}</span>
        <div class="flex items-center gap-1">
          <!-- Edit indicator -->
          <span v-if="message.edit_count > 0" class="italic">{{ t('messaging.edited') }}</span>

          <!-- Delivery status for sent messages -->
          <div v-if="isFromSender" class="flex items-center gap-1">
            <Check
              v-if="message.delivery_status === 'sent'"
              class="h-3 w-3"
              :class="statusIconClasses"
            />
            <CheckCheck
              v-else-if="message.delivery_status === 'delivered'"
              class="h-3 w-3"
              :class="statusIconClasses"
            />
            <CheckCheck
              v-else-if="message.delivery_status === 'read'"
              class="h-3 w-3"
              :class="statusIconClasses"
            />
            <Clock v-else-if="message.delivery_status === 'sending'" class="h-3 w-3 animate-spin" />
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t, locale } = useI18n()
import { computed } from 'vue'
import { Reply, Check, CheckCheck, Clock } from '@lucide/vue'
import { base64ToUtf8 } from '@/utils/crypto'
import type { Message } from '@/types/messaging'

interface Props {
  message: Message
  isFromSender: boolean
}

const props = defineProps<Props>()

// Computed properties
const bubbleClasses = computed(() =>
  props.isFromSender ? 'assistant-bubble-user' : 'assistant-bubble-assistant'
)

const metadataClasses = computed(() => (props.isFromSender ? 'text-white/70' : 'text-gray-500'))

const statusIconClasses = computed(() => (props.isFromSender ? 'text-white/80' : 'text-gray-400'))

// Methods
const getMessagePreview = (): string => {
  if (props.message.message_type === 'text') {
    try {
      return base64ToUtf8(props.message.encrypted_content)
    } catch {
      return t('messaging.unavailable')
    }
  } else if (props.message.message_type === 'image') {
    return t('messaging.image')
  } else if (props.message.message_type === 'file') {
    return t('messaging.file')
  } else {
    return t('messaging.unavailable')
  }
}

const formatTime = (timestamp: string): string => {
  const date = new Date(timestamp)
  return date.toLocaleTimeString(locale.value, { hour: '2-digit', minute: '2-digit' })
}
</script>
