<template>
  <div class="chat-page h-full min-h-0 flex flex-col overflow-hidden">
    <!-- Chat Header -->
    <header class="page-header-shell shrink-0">
      <div class="flex items-center justify-between gap-3">
        <div class="flex min-w-0 items-center gap-3">
          <!-- Back button on mobile -->
          <IconButtonGhost
            class="sm:hidden"
            :aria-label="t('messaging.inbox')"
            @click="router.push(localePath('/messages'))"
          >
            <ArrowLeft class="h-5 w-5" />
          </IconButtonGhost>

          <!-- Thread info -->
          <div class="flex min-w-0 items-center gap-3">
            <div class="relative">
              <div class="avatar-placeholder-sm shrink-0">
                {{ getThreadInitials() }}
              </div>
              <!-- Online indicator for direct messages -->
              <div
                v-if="thread?.thread_type === 'direct' && isUserOnline(getOtherParticipantId())"
                class="absolute -bottom-0.5 -right-0.5 h-3 w-3 rounded-full border-2 border-white bg-green-400"
              />
            </div>
            <div class="min-w-0">
              <h1 class="truncate text-lg font-semibold text-gray-900">
                {{ getThreadDisplayName() }}
              </h1>
              <p class="min-h-5 truncate text-sm text-gray-500">
                {{ getThreadSubtitle() }}
              </p>
            </div>
          </div>
        </div>

        <!-- Header actions -->
        <div class="flex shrink-0 items-center gap-2">
          <IconButtonGhost
            :title="t('messaging.info')"
            :aria-label="t('messaging.info')"
            :disabled="!thread"
            @click="showThreadInfo = true"
          >
            <Info class="h-5 w-5" />
          </IconButtonGhost>
        </div>
      </div>
    </header>

    <!-- Messages Area -->
    <main class="assistant-messages-pane flex flex-col flex-1 min-h-0 overflow-hidden relative">
      <!-- Loading state -->
      <div v-if="isLoading" class="flex min-h-0 flex-1 items-center justify-center">
        <span
          class="inline-block h-8 w-8 animate-spin rounded-full border-b-2 border-blue-600"
          aria-hidden="true"
        />
      </div>

      <div
        v-else-if="loadError"
        role="alert"
        class="flex flex-col items-center justify-center flex-1 gap-3 text-center"
      >
        {{ t('messaging.load')
        }}<Button type="button" variant="neutral" @click="loadConversation">{{
          t('messaging.retry')
        }}</Button>
      </div>
      <div
        v-else-if="messages.length > 0"
        ref="messagesContainer"
        class="flex-1 min-h-0 overflow-y-auto px-4 py-4"
      >
        <MessageList :messages="messages" :current-user-id="currentUserId as number" />

        <!-- Typing indicator -->
        <div v-if="typingText" class="flex items-center gap-2 px-4 py-2 text-sm text-gray-500">
          <div class="flex gap-1">
            <div
              class="w-2 h-2 bg-gray-400 rounded-full animate-bounce"
              style="animation-delay: 0ms"
            ></div>
            <div
              class="w-2 h-2 bg-gray-400 rounded-full animate-bounce"
              style="animation-delay: 150ms"
            ></div>
            <div
              class="w-2 h-2 bg-gray-400 rounded-full animate-bounce"
              style="animation-delay: 300ms"
            ></div>
          </div>
          <span>{{ typingText }}</span>
        </div>
      </div>

      <!-- Empty state -->
      <div v-else class="empty-state-panel flex-1 justify-center">
        <MessageCircle class="h-12 w-12 text-gray-400 mb-4" />
        <h3 class="text-lg font-medium text-gray-900 mb-2">{{ t('messaging.blank') }}</h3>
        <p class="text-gray-500">{{ t('messaging.write') }}</p>
      </div>

      <!-- Message Input -->
      <div class="bg-white border-t border-gray-200 px-2 py-2 sm:px-4 shrink-0">
        <MessageInput
          :key="threadId"
          :thread-id="threadId"
          :disabled="!thread"
          @message-sent="handleMessageSent"
          @typing-start="handleTypingStart"
          @typing-stop="handleTypingStop"
        />
      </div>
    </main>

    <!-- Thread Info Sidebar -->
    <ThreadInfoSidebar
      v-if="showThreadInfo && thread"
      :thread="thread"
      @close="showThreadInfo = false"
      @participant-add="handleThreadUpdate"
      @participant-remove="handleParticipantRemove"
    />
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
import { useSeoHead } from '@/composables/useSeoHead'

import { useLocalePath } from '@/composables/useLocalePath'
const localePath = useLocalePath()
useSeoHead({ title: () => t('messaging.inbox'), robots: 'noindex, nofollow' })
import { mergeMessages } from '@/utils/chat'
import { Button, IconButtonGhost } from '@packages/ui'
import { ref, computed, onMounted, onUnmounted, nextTick, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ArrowLeft, Info, MessageCircle } from '@lucide/vue'
import { useAuth } from '@/composables/useAuth'
import {
  getThread,
  getMessages,
  markThreadRead,
  removeParticipant,
} from '@/services/messaging/messagingApi'
import { webSocketService } from '@/services/messaging/WebSocketService'
import { usePresence } from '@/services/messaging/PresenceService'
import { useTyping } from '@/services/messaging/TypingService'
import MessageList from '@/components/messaging/chat/MessageList.vue'
import MessageInput from '@/components/messaging/chat/MessageInput.vue'
import ThreadInfoSidebar from '@/components/messaging/chat/ThreadInfoSidebar.vue'
import type { Thread, Message } from '@/types/messaging'

const route = useRoute()
const router = useRouter()
const auth = useAuth()
const { isUserOnline } = usePresence()
const { getTypingText } = useTyping()

// Reactive state
const thread = ref<Thread | null>(null)
const messages = ref<Message[]>([])
const isLoading = ref(true)
const showThreadInfo = ref(false)
const messagesContainer = ref<HTMLElement>()
const currentUserId = computed(() => auth.state.userId)

// Computed properties
const threadId = computed(() => Number(route.params.threadId))
const typingText = computed(() => {
  if (!thread.value) return ''
  return getTypingText(thread.value.thread_id, currentUserId.value)
})

// Methods
const loadError = ref(false)
let version = 0
let joined = 0
function leave() {
  if (joined) webSocketService.leaveThread(joined)
  joined = 0
}
async function loadConversation() {
  const id = threadId.value
  const request = ++version
  leave()
  thread.value = null
  messages.value = []
  showThreadInfo.value = false
  isLoading.value = true
  loadError.value = false
  try {
    if (!Number.isSafeInteger(id) || id <= 0) {
      loadError.value = true
      return
    }
    void webSocketService
      .connect(auth.state.accessToken)
      .then(() => {
        if (request === version && !loadError.value) {
          webSocketService.joinThread(id)
          joined = id
        }
      })
      .catch(() => {}) // HTTP history remains usable offline from live updates.
    const [details, history] = await Promise.all([getThread(id), getMessages(id)])
    if (request !== version) return
    if (details.thread_id !== id) {
      loadError.value = true
      leave()
      return
    }
    thread.value = details
    messages.value = mergeMessages(id, history.messages, messages.value)
  } catch {
    if (request === version) {
      loadError.value = true
      leave()
    }
  } finally {
    if (request === version) isLoading.value = false
  }
  await scrollToBottom()
  if (request === version && thread.value) void markThreadRead(id).catch(() => {})
}

const getThreadDisplayName = (): string => {
  if (!thread.value) return t('messaging.inbox')

  if (thread.value.thread_name) {
    return thread.value.thread_name
  }

  if (thread.value.thread_type === 'direct' && thread.value.participants) {
    const otherParticipant = thread.value.participants.find(
      (p) => p.user_id !== currentUserId.value
    )
    return otherParticipant?.username || t('messaging.direct')
  }

  return thread.value.thread_type === 'group' ? t('messaging.group') : t('messaging.inbox')
}

const getThreadInitials = (): string => {
  const name = getThreadDisplayName()

  if (thread.value?.thread_type === 'group') {
    return name
      .split(' ')
      .map((word) => word[0])
      .join('')
      .toUpperCase()
      .slice(0, 2)
  }

  return name[0]?.toUpperCase() || '?'
}

const getOtherParticipantId = (): number => {
  if (!thread.value || thread.value.thread_type !== 'direct') return 0

  const otherParticipant = thread.value.participants?.find((p) => p.user_id !== currentUserId.value)
  return otherParticipant?.user_id || 0
}

const getThreadSubtitle = (): string => {
  if (!thread.value) return ''

  if (thread.value.thread_type === 'direct') {
    const otherParticipant = thread.value.participants?.find(
      (p) => p.user_id !== currentUserId.value
    )
    if (otherParticipant) {
      return isUserOnline(otherParticipant.user_id) ? t('messaging.online') : t('messaging.offline')
    }
  }

  return `${t('messaging.people')} · ${thread.value.participant_count}`
}

const scrollToBottom = async () => {
  await nextTick()
  if (messagesContainer.value) {
    messagesContainer.value.scrollTop = messagesContainer.value.scrollHeight
  }
}

function handleMessageSent(message: Message) {
  if (message.thread_id !== threadId.value) return
  messages.value = mergeMessages(threadId.value, messages.value, [message])
  if (thread.value) void scrollToBottom()
}
const handleTypingStart = () => {
  if (thread.value) {
    useTyping().sendTypingIndicator(thread.value.thread_id, true)
  }
}

const handleTypingStop = () => {
  if (thread.value) {
    useTyping().sendTypingIndicator(thread.value.thread_id, false)
  }
}

async function handleThreadUpdate() {
  const id = threadId.value
  const request = version
  if (!thread.value) return
  try {
    const details = await getThread(id)
    if (version === request && details.thread_id === id) thread.value = details
  } catch {
    if (version === request) void loadConversation()
  }
}
async function handleParticipantRemove(userId: number) {
  const id = threadId.value
  try {
    await removeParticipant(id, userId)
    if (id !== threadId.value) return
    if (userId === currentUserId.value) await router.push(localePath('/messages'))
    else await handleThreadUpdate()
  } catch {
    if (id === threadId.value) window.alert(t('messaging.error'))
  }
}
function handleNewMessage(message: Message) {
  if (message.thread_id !== threadId.value) return
  handleMessageSent(message)
  if (thread.value && message.sender_id !== currentUserId.value)
    void markThreadRead(threadId.value).catch(() => {})
}
watch(threadId, loadConversation)
onMounted(() => {
  webSocketService.on('message:new', handleNewMessage)
  webSocketService.on('thread:updated', handleThreadUpdate)
  void loadConversation()
})
onUnmounted(() => {
  version++
  leave()
  webSocketService.off('message:new', handleNewMessage)
  webSocketService.off('thread:updated', handleThreadUpdate)
})
</script>

<style scoped>
.chat-page {
  /* fill the full-height parent from route meta.fullHeight */
  height: 100%;
  min-height: 0;
}

/* Typing indicator animation */
@keyframes bounce {
  0%,
  80%,
  100% {
    transform: scale(0);
  }
  40% {
    transform: scale(1);
  }
}

.animate-bounce {
  animation: bounce 1.4s infinite ease-in-out both;
}
</style>
