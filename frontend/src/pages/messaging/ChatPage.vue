<template>
  <div class="chat-page h-full min-h-0 flex flex-col overflow-hidden">
    <!-- Chat Header -->
    <header class="page-header-shell shrink-0">
      <div class="flex items-center justify-between gap-3">
        <div class="flex min-w-0 items-center gap-3">
          <!-- Back button on mobile -->
          <IconButtonGhost class="sm:hidden" @click="$router.back()">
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
          <IconButtonGhost title="Start video call" @click="startCall">
            <Video class="h-5 w-5" />
          </IconButtonGhost>
          <IconButtonGhost title="Thread info" @click="showThreadInfo = true">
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

      <!-- Messages list -->
      <div
        v-else-if="messages.length > 0"
        ref="messagesContainer"
        class="flex-1 min-h-0 overflow-y-auto px-4 py-4"
      >
        <MessageList
          :messages="messages"
          :current-user-id="currentUserId as number"
          @message-click="handleMessageClick"
        />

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
        <h3 class="text-lg font-medium text-gray-900 mb-2">No messages yet</h3>
        <p class="text-gray-500">Start the conversation with a message</p>
      </div>

      <!-- Message Input -->
      <div class="bg-white border-t border-gray-200 px-4 py-3 shrink-0">
        <MessageInput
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
      @participant-add="handleParticipantAdd"
      @participant-remove="handleParticipantRemove"
    />
  </div>
</template>

<script setup lang="ts">
import { useSeoHead } from '@/composables/useSeoHead'

useSeoHead({ title: 'Conversation', robots: 'noindex, nofollow' })
import { IconButtonGhost } from '@packages/ui'
import { ref, computed, onMounted, onUnmounted, nextTick, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ArrowLeft, Video, Info, MessageCircle } from '@lucide/vue'
import { useAuth } from '@/composables/useAuth'
import { getThread, getMessages, markThreadRead } from '@/services/messaging/messagingApi'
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
const threadId = computed(() => parseInt(route.params.threadId as string))
const typingText = computed(() => {
  if (!thread.value) return ''
  return getTypingText(thread.value.thread_id, currentUserId.value)
})

// Methods
const loadThread = async () => {
  try {
    const response = await getThread(threadId.value)
    thread.value = response
  } catch (error) {
    console.error('Failed to load thread:', error)
    router.push('/messages')
  }
}

const loadMessages = async () => {
  try {
    isLoading.value = true
    const response = await getMessages(threadId.value)
    // Server returns newest first; display oldest first for chat UI.
    messages.value = [...response.messages].reverse()
  } catch (error) {
    console.error('Failed to load messages:', error)
  } finally {
    isLoading.value = false
  }
}

const getThreadDisplayName = (): string => {
  if (!thread.value) return 'Unknown'

  if (thread.value.thread_name) {
    return thread.value.thread_name
  }

  if (thread.value.thread_type === 'direct' && thread.value.participants) {
    const otherParticipant = thread.value.participants.find(
      (p) => p.user_id !== currentUserId.value
    )
    return otherParticipant?.username || 'Unknown User'
  }

  return thread.value.thread_type === 'group' ? 'Group Chat' : 'Unknown'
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
      return isUserOnline(otherParticipant.user_id) ? 'Online' : 'Offline'
    }
  }

  return `${thread.value.participant_count} members`
}

const scrollToBottom = async () => {
  await nextTick()
  if (messagesContainer.value) {
    messagesContainer.value.scrollTop = messagesContainer.value.scrollHeight
  }
}

const handleMessageClick = (message: Message) => {
  // Handle message click (e.g., reply, edit, delete)
  console.log('Message clicked:', message)
}

const handleMessageSent = (message: Message) => {
  messages.value.push(message)
  scrollToBottom()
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

const startCall = () => {
  if (thread.value) {
    router.push(`/call/new?threadId=${thread.value.thread_id}`)
  }
}

const handleParticipantAdd = (userId: number) => {
  // Handle participant addition
  console.log('Add participant:', userId)
}

const handleParticipantRemove = (userId: number) => {
  // Handle participant removal
  console.log('Remove participant:', userId)
}

// WebSocket event handlers
const handleNewMessage = async (message: Message) => {
  if (message.thread_id === threadId.value) {
    messages.value.push(message)
    scrollToBottom()

    if (message.sender_id !== currentUserId.value) {
      try {
        await markThreadRead(threadId.value)
      } catch (error) {
        console.error('Failed to mark thread read:', error)
      }
    }
  }
}

const handleThreadUpdate = () => {
  loadThread()
}

// Watch for route changes
watch(
  () => route.params.threadId,
  async (newThreadId, oldThreadId) => {
    if (newThreadId) {
      const newId = parseInt(newThreadId as string)
      await loadThread()
      await loadMessages()

      if (oldThreadId) {
        webSocketService.leaveThread(parseInt(oldThreadId as string))
      }
      webSocketService.joinThread(newId)

      try {
        await markThreadRead(newId)
      } catch (error) {
        console.error('Failed to mark thread read:', error)
      }
    }
  }
)

// Lifecycle
onMounted(async () => {
  if (!auth.state.isLoggedIn) {
    router.push('/login')
    return
  }

  await loadThread()
  await loadMessages()
  await scrollToBottom()

  try {
    await markThreadRead(threadId.value)
  } catch (error) {
    console.error('Failed to mark thread read:', error)
  }

  // Set up WebSocket listeners
  webSocketService.on('message:new', handleNewMessage)
  webSocketService.on('thread:updated', handleThreadUpdate)

  // Connect to WebSocket and join this thread
  try {
    await webSocketService.connect(auth.state.accessToken)
    webSocketService.joinThread(threadId.value)
  } catch (error) {
    console.warn('Failed to connect WebSocket:', error)
  }
})

onUnmounted(() => {
  // Clean up WebSocket listeners
  webSocketService.off('message:new', handleNewMessage)
  webSocketService.off('thread:updated', handleThreadUpdate)

  webSocketService.leaveThread(threadId.value)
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
