<template>
  <div class="messages-page flex flex-col h-full min-h-0">
    <!-- Header -->
    <header class="page-header-shell">
      <div class="flex items-center justify-between gap-3">
        <div class="flex items-center gap-3">
          <h1 class="page-section-title">{{ t('messaging.inbox') }}</h1>
          <span
            v-if="unreadCount > 0"
            class="badge badge-muted whitespace-nowrap"
            :title="t('messaging.unread')"
          >
            {{ unreadCount > 99 ? '99+' : unreadCount }}
          </span>
        </div>
        <Button
          variant="create"
          class="!min-h-11 !min-w-11"
          :aria-label="t('messaging.new')"
          type="button"
          @click="showNewChatModal = true"
        >
          <Plus class="h-4 w-4" />
          <span class="hidden sm:inline">{{ t('messaging.new') }}</span>
        </Button>
      </div>

      <!-- Search and Filter -->
      <div class="mt-2 grid grid-cols-[minmax(0,1fr)_minmax(6rem,32%)] gap-2">
        <div class="min-w-0">
          <Input
            v-model="searchQuery"
            type="text"
            search-icon
            data-live-search
            :placeholder="t('messaging.search')"
            :aria-label="t('messaging.search')"
            class="input-field !min-h-11"
          />
        </div>
        <Select
          v-model="filterType"
          class="input-field !min-h-11"
          :options="[
            { value: 'all', label: t('messaging.all') },
            { value: 'direct', label: t('messaging.direct') },
            { value: 'group', label: t('messaging.group') },
          ]"
          :aria-label="t('messaging.group')"
        />
      </div>
    </header>

    <!-- Thread List -->
    <main class="assistant-messages-pane flex flex-col min-h-0 flex-1 overflow-hidden">
      <div v-if="failed" role="alert" class="flex flex-col gap-3 items-center m-auto">
        {{ t('messaging.load')
        }}<Button type="button" variant="neutral" @click="fetchThreads()">{{
          t('messaging.retry')
        }}</Button>
      </div>
      <div v-else-if="isLoading" class="card-study-area">
        <span
          class="inline-block h-8 w-8 animate-spin rounded-full border-b-2 border-blue-600"
          aria-hidden="true"
        />
      </div>

      <div v-else-if="filteredThreads.length === 0" class="empty-state-panel flex-1 justify-center">
        <MessageCircle class="h-12 w-12 text-gray-400 mb-4" />
        <h3 class="text-lg font-medium text-gray-900 mb-2">
          {{ t(searchQuery ? 'messaging.none' : 'messaging.empty') }}
        </h3>
        <Button
          v-if="!searchQuery"
          variant="create"
          class="!min-h-11 !min-w-11"
          :aria-label="t('messaging.new')"
          type="button"
          @click="showNewChatModal = true"
        >
          <Plus class="h-4 w-4" />
          {{ t('messaging.new') }}
        </Button>
      </div>

      <div v-else class="flex flex-col min-h-0 flex-1 overflow-hidden">
        <div class="flex-1 overflow-y-auto min-h-0">
          <ThreadList
            :threads="filteredThreads"
            @thread-click="openChat"
            @thread-delete="handleThreadDelete"
          />
        </div>

        <!-- Load More -->
        <div v-if="hasMore" class="p-4 text-center shrink-0 border-t border-gray-200">
          <Button variant="empty" type="button" :disabled="isLoadingMore" @click="loadMore">
            <span
              v-if="isLoadingMore"
              class="inline-block h-4 w-4 animate-spin rounded-full border-2 border-current border-t-transparent"
              aria-hidden="true"
            ></span>
            {{ t('messaging.more') }}
          </Button>
        </div>
      </div>
    </main>

    <!-- New Chat Modal -->
    <NewChatModal
      v-if="showNewChatModal"
      :existing-threads="threads"
      @close="showNewChatModal = false"
      @thread-created="openChat"
      @open-thread="openChat"
    />
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { createIdleLiveSearchBlur } from '@/utils/liveSearchBlur'
const { t } = useI18n()
import { useSeoHead } from '@/composables/useSeoHead'

import { useLocalePath } from '@/composables/useLocalePath'
const localePath = useLocalePath()
useSeoHead({ title: () => t('messaging.inbox'), robots: 'noindex, nofollow' })
import { Button, Input, Select } from '@packages/ui'
import { ref, computed, onUnmounted, onMounted, watch } from 'vue'
import { useRouter } from 'vue-router'
import { MessageCircle, Plus } from '@lucide/vue'
import { useAuth } from '@/composables/useAuth'
import { getThreads, deleteThread } from '@/services/messaging/messagingApi'
import { webSocketService } from '@/services/messaging/WebSocketService'
import ThreadList from '@/components/messaging/chat/ThreadList.vue'
import NewChatModal from '@/components/messaging/chat/NewChatModal.vue'
import type { Thread, GetThreadsQuery } from '@/types/messaging'

const router = useRouter()
const auth = useAuth()

// Reactive state
const threads = ref<Thread[]>([])
const isLoading = ref(true)
const isLoadingMore = ref(false)
const searchQuery = ref('')

const failed = ref(false)
let version = 0
const filterType = ref<'all' | 'direct' | 'group'>('all')
const showNewChatModal = ref(false)
const currentPage = ref(1)
const hasMore = ref(true)
const total = ref(0)

// Computed properties
const filteredThreads = computed(() => {
  let filtered = threads.value

  // Apply search filter
  if (searchQuery.value) {
    const query = searchQuery.value.toLowerCase()
    filtered = filtered.filter(
      (thread) =>
        thread.thread_name?.toLowerCase().includes(query) ||
        thread.participants?.some((p) => p.username.toLowerCase().includes(query))
    )
  }

  // Apply type filter
  if (filterType.value !== 'all') {
    filtered = filtered.filter((thread) => thread.thread_type === filterType.value)
  }

  return filtered
})

const unreadCount = computed(() => {
  return threads.value.reduce((total, thread) => total + thread.unread_count, 0)
})

// Methods
const fetchThreads = async (page: number = 1, append: boolean = false) => {
  const request = ++version
  failed.value = false
  try {
    if (!append) {
      isLoading.value = true
    } else {
      isLoadingMore.value = true
    }

    const query: GetThreadsQuery = {
      page,
      per_page: 20,
      thread_type: filterType.value !== 'all' ? filterType.value : undefined,
      search: searchQuery.value || undefined,
    }

    const response = await getThreads(query)
    if (request !== version) return

    if (append) {
      threads.value.push(...response.threads)
    } else {
      threads.value = response.threads
    }

    total.value = response.total_count
    hasMore.value = response.has_more
    currentPage.value = page
  } catch {
    if (request === version) failed.value = true
  } finally {
    if (request === version) {
      isLoading.value = false
      isLoadingMore.value = false
    }
  }
}

const loadMore = async () => {
  if (hasMore.value && !isLoadingMore.value) {
    await fetchThreads(currentPage.value + 1, true)
  }
}

watch([searchQuery, filterType], (_, __, onCleanup) => {
  version++
  isLoading.value = true
  const timer = setTimeout(() => fetchThreads(), 250)
  onCleanup(() => clearTimeout(timer))
})
const openChat = (thread: Thread) => {
  showNewChatModal.value = false
  router.push(localePath(`/messages/${thread.thread_id}`))
}

const handleThreadDelete = async (thread: Thread) => {
  if (confirm(t('messaging.confirm'))) {
    try {
      await deleteThread(thread.thread_id)
      threads.value = threads.value.filter((t) => t.thread_id !== thread.thread_id)
    } catch {
      window.alert(t('messaging.error'))
    }
  }
}
function refresh() {
  if (auth.state.isLoggedIn) void fetchThreads()
}
onMounted(() => {
  webSocketService.on('message:new', refresh)
  webSocketService.on('thread:updated', refresh)
  watch(
    () => auth.state.isLoggedIn,
    (loggedIn) => {
      version++
      threads.value = []
      if (loggedIn) {
        refresh()
        void webSocketService.connect(auth.state.accessToken).catch(() => {})
      }
    },
    { immediate: true }
  )
})

// Once the user stops typing in the live search, drop focus so the mobile keyboard closes.
const idleSearchBlur = createIdleLiveSearchBlur()
watch(searchQuery, (q) => idleSearchBlur.schedule(q))
onUnmounted(() => idleSearchBlur.cancel())

onUnmounted(() => {
  version++
  webSocketService.off('message:new', refresh)
  webSocketService.off('thread:updated', refresh)
})
</script>
