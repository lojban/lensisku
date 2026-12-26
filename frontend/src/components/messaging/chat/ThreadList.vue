<template>
  <div class="thread-list divide-y divide-gray-100">
    <div
      v-for="thread in threads"
      :key="thread.thread_id"
      class="message-thread-card message-thread-card--clickable flex items-center gap-2 p-2 sm:p-4"
      :class="{ 'bg-blue-50/60': thread.unread_count > 0 }"
      @click="$emit('thread-click', thread)"
    >
      <!-- Avatar -->
      <div class="shrink-0">
        <div class="relative">
          <div class="avatar-placeholder-sm !w-10 !h-10">
            {{ getThreadInitials(thread) }}
          </div>
          <!-- Online indicator for direct messages -->
          <div
            v-if="thread.thread_type === 'direct' && isUserOnline(getOtherParticipantId(thread))"
            class="absolute -bottom-0.5 -right-0.5 h-3.5 w-3.5 rounded-full border-2 border-white bg-green-400"
          />
        </div>
      </div>

      <!-- Thread Info -->
      <div class="min-w-0 flex-1">
        <div class="flex items-center justify-between gap-2 mb-0.5">
          <h3 class="min-w-0 flex-1 text-base font-semibold text-blue-700">
            <button
              type="button"
              class="block w-full text-left hover:underline"
              @click.stop="$emit('thread-click', thread)"
            >
              <span class="block truncate">{{ getThreadDisplayName(thread) }}</span>
            </button>
          </h3>
          <span class="shrink-0 card-meta-date whitespace-nowrap">
            {{ formatTime(thread.last_message_at || thread.updated_at) }}
          </span>
        </div>

        <div class="flex items-center justify-between gap-2">
          <p class="min-w-0 truncate text-sm text-gray-600">
            {{ thread.last_message_preview || t('messaging.blank') }}
          </p>
          <div class="flex items-center gap-2 shrink-0">
            <!-- Unread count badge -->
            <span
              v-if="thread.unread_count > 0"
              class="inline-flex items-center justify-center rounded-full text-xs font-medium bg-blue-600 text-white"
              :class="thread.unread_count > 9 ? 'px-2 py-0.5' : 'h-5 w-5'"
            >
              {{ thread.unread_count > 99 ? '99+' : thread.unread_count }}
            </span>

            <!-- Thread type indicator -->
            <span class="text-gray-400">
              <Users v-if="thread.thread_type === 'group'" class="h-3 w-3" />
              <User v-else class="h-3 w-3" />
            </span>
          </div>
        </div>

        <!-- Participants for group chats -->
        <div
          v-if="thread.thread_type === 'group' && thread.participants"
          class="mt-1 flex items-center gap-1 text-xs text-gray-500"
        >
          <Users class="h-3 w-3" />
          {{ t('messaging.people') }} · {{ thread.participant_count }}
        </div>
      </div>

      <!-- Actions -->
      <div class="shrink-0">
        <div class="relative">
          <IconButtonGhost :aria-label="t('messaging.info')" @click.stop="toggleThreadMenu(thread)">
            <MoreVertical class="h-4 w-4" />
          </IconButtonGhost>

          <!-- Dropdown menu -->
          <div
            v-if="activeMenu === thread.thread_id"
            class="dropdown-menu-panel absolute right-0 top-full mt-1 w-48 py-1"
          >
            <Button
              variant="neutral"
              type="button"
              class="block w-full text-left px-4 py-2 text-sm text-gray-700 hover:bg-gray-100"
              @click.stop="markAsRead(thread)"
            >
              {{ t('messaging.read') }}
            </Button>

            <Button
              variant="neutral"
              type="button"
              class="block w-full text-left px-4 py-2 text-sm text-red-600 hover:bg-red-50"
              @click.stop="$emit('thread-delete', thread)"
            >
              {{ t('messaging.delete') }}
            </Button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t, locale } = useI18n()
import { Button, IconButtonGhost } from '@packages/ui'
import { ref, onMounted, onUnmounted } from 'vue'
import { Users, User, MoreVertical } from '@lucide/vue'
import { useAuth } from '@/composables/useAuth'
import { usePresence } from '@/services/messaging/PresenceService'
import { markThreadRead } from '@/services/messaging/messagingApi'
import type { Thread } from '@/types/messaging'

interface Props {
  threads: Thread[]
}

defineProps<Props>()

defineEmits<{
  'thread-click': [thread: Thread]
  'thread-delete': [thread: Thread]
}>()

const auth = useAuth()
const { isUserOnline } = usePresence()

// Reactive state
const activeMenu = ref<number | null>(null)
let clickOutsideCleanup: (() => void) | null = null

// Methods
const getThreadDisplayName = (thread: Thread): string => {
  if (thread.thread_name) {
    return thread.thread_name
  }

  if (thread.thread_type === 'direct' && thread.participants) {
    const otherParticipant = thread.participants.find((p) => p.user_id !== auth.state.userId)
    return otherParticipant?.username || t('messaging.direct')
  }

  return thread.thread_type === 'group' ? t('messaging.group') : t('messaging.inbox')
}

const getThreadInitials = (thread: Thread): string => {
  const name = getThreadDisplayName(thread)

  if (thread.thread_type === 'group') {
    return name
      .split(' ')
      .map((word) => word[0])
      .join('')
      .toUpperCase()
      .slice(0, 2)
  }

  // For direct messages, use the other user's initial
  return name[0]?.toUpperCase() || '?'
}

const getOtherParticipantId = (thread: Thread): number => {
  if (thread.thread_type === 'direct' && thread.participants) {
    const otherParticipant = thread.participants.find((p) => p.user_id !== auth.state.userId)
    return otherParticipant?.user_id || 0
  }
  return 0
}

const formatTime = (timestamp: string): string => {
  const date = new Date(timestamp)
  return date.toDateString() === new Date().toDateString()
    ? date.toLocaleTimeString(locale.value, { hour: '2-digit', minute: '2-digit' })
    : date.toLocaleDateString(locale.value, { month: 'numeric', day: 'numeric' })
}
const toggleThreadMenu = (thread: Thread) => {
  if (activeMenu.value === thread.thread_id) {
    activeMenu.value = null
  } else {
    activeMenu.value = thread.thread_id
  }
}

const markAsRead = async (thread: Thread) => {
  try {
    await markThreadRead(thread.thread_id)
    thread.unread_count = 0
  } catch {
    window.alert(t('messaging.error'))
  }
  activeMenu.value = null
}

// Close menu when clicking outside
const handleClickOutside = () => {
  activeMenu.value = null
}

onMounted(() => {
  document.addEventListener('click', handleClickOutside)
  clickOutsideCleanup = () => document.removeEventListener('click', handleClickOutside)
})

onUnmounted(() => {
  clickOutsideCleanup?.()
})
</script>

<style scoped>
/* Custom scrollbar for thread list */
.thread-list {
  scrollbar-width: thin;
  scrollbar-color: #e5e7eb #f9fafb;
}

.thread-list::-webkit-scrollbar {
  width: 6px;
}

.thread-list::-webkit-scrollbar-track {
  background: #f9fafb;
}

.thread-list::-webkit-scrollbar-thumb {
  background-color: #e5e7eb;
  border-radius: 3px;
}

.thread-list::-webkit-scrollbar-thumb:hover {
  background-color: #d1d5db;
}
</style>
