<template>
  <div
    :class="
      isFullPage
        ? 'h-full'
        : 'fixed inset-0 z-[100] flex items-start justify-center p-2 pt-[8dvh] bg-black/50'
    "
    :role="isFullPage ? undefined : 'dialog'"
    :aria-modal="isFullPage ? undefined : true"
    :aria-label="t('messaging.new')"
    @click.self="!isFullPage && $emit('close')"
    @keydown.esc="$emit('close')"
  >
    <div
      class="mx-auto w-full max-w-lg flex flex-col overflow-hidden bg-white"
      :class="isFullPage ? 'h-full' : 'rounded-xl shadow-xl max-h-full'"
    >
      <h2 v-if="!isFullPage" class="px-4 pt-4 text-lg font-semibold">{{ t('messaging.new') }}</h2>
      <div class="min-h-0 overflow-y-auto p-4" :class="{ 'flex-1': isFullPage }">
        <!-- Chat Type Selection -->
        <div class="mb-4">
          <div class="flex gap-3">
            <label class="flex min-h-11 items-center gap-2">
              <Radio v-model="chatType" type="radio" value="direct" class="checkbox-toggle" />
              <span class="text-sm text-gray-700">{{ t('messaging.direct') }}</span>
            </label>
            <label class="flex min-h-11 items-center gap-2">
              <Radio v-model="chatType" type="radio" value="group" class="checkbox-toggle" />
              <span class="text-sm text-gray-700">{{ t('messaging.group') }}</span>
            </label>
          </div>
        </div>

        <!-- Thread Name (for group chats) -->
        <div v-if="chatType === 'group'" class="mb-4">
          <label for="thread-name" class="filters-field-label">{{ t('messaging.name') }}</label>
          <Input
            id="thread-name"
            v-model="threadName"
            type="text"
            :placeholder="t('messaging.name')"
            class="input-field w-full"
          />
        </div>

        <!-- Participants Search -->
        <div class="mb-4">
          <label for="participants" class="filters-field-label">{{ t('messaging.people') }}</label>
          <Input
            id="participants"
            v-model="searchQuery"
            type="text"
            search-icon
            :placeholder="t('messaging.find')"
            class="input-field w-full"
          />
        </div>

        <!-- Selected Participants -->
        <div v-if="selectedParticipants.length > 0" class="mb-4 flex flex-wrap gap-2">
          <div
            v-for="participant in selectedParticipants"
            :key="participant.user_id"
            class="badge max-w-full bg-blue-100 text-blue-800 inline-flex items-center gap-1"
          >
            <span class="truncate">{{ participant.username }}</span>
            <IconButtonGhost
              class="--compact"
              :aria-label="t('messaging.remove')"
              @click="removeParticipant(participant.user_id)"
            >
              <X class="h-3 w-3" />
            </IconButtonGhost>
          </div>
        </div>

        <!-- User Search Results -->
        <div v-if="searchResults.length > 0" class="mb-4">
          <div class="max-h-48 overflow-y-auto rounded-lg border border-gray-200 p-2 space-y-1">
            <button
              v-for="user in searchResults"
              :key="user.user_id"
              type="button"
              :disabled="isCreating"
              class="flex w-full min-h-11 items-center gap-3 rounded-lg px-2 hover:bg-blue-50"
              :class="isParticipantSelected(user.user_id) ? 'bg-blue-100' : 'bg-white'"
              :aria-pressed="chatType === 'group' ? isParticipantSelected(user.user_id) : undefined"
              :aria-label="user.username"
              @click="handleUserClick(user)"
            >
              <Check
                v-if="chatType === 'group' && isParticipantSelected(user.user_id)"
                class="w-4 shrink-0"
                aria-hidden="true"
              />
              <span class="avatar-placeholder-sm !h-8 !w-8 shrink-0 text-xs">
                {{ user.username[0]?.toUpperCase() }}
              </span>
              <span class="min-w-0 flex-1 text-left">
                <span class="block truncate text-sm font-medium text-gray-900">{{
                  user.username
                }}</span>
                <span v-if="user.realname" class="block truncate text-xs text-gray-500">
                  {{ user.realname }}
                </span>
              </span>
            </button>
          </div>
        </div>

        <!-- Error Message -->
        <div
          v-if="errorMessage"
          role="alert"
          class="mb-4 rounded-md bg-red-50 px-3 py-2 text-sm text-red-600"
        >
          {{ errorMessage }}
        </div>

        <!-- No Results -->
        <div
          v-if="!errorMessage && searchQuery.trim() && searchResults.length === 0 && !isSearching"
          class="text-center py-4 text-gray-500"
        >
          {{ t('messaging.none') }}
        </div>
      </div>

      <!-- Modal Actions -->
      <div class="p-3 border-t border-gray-100 flex justify-end gap-3 shrink-0">
        <Button variant="cancel" class="!min-h-11" type="button" @click="$emit('close')">{{
          t('messaging.cancel')
        }}</Button>
        <Button
          v-if="chatType === 'group'"
          variant="create"
          class="!min-h-11"
          type="button"
          :disabled="!canCreate || isCreating"
          @click="createThread"
        >
          <span
            v-if="isCreating"
            class="inline-block h-4 w-4 animate-spin rounded-full border-b-2 border-current"
            aria-hidden="true"
          />
          {{ t('messaging.create') }}
        </Button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
import { Button, IconButtonGhost, Input, Radio } from '@packages/ui'
import { ref, computed, watch } from 'vue'
import { Check, X } from '@lucide/vue'
import { useAuth } from '@/composables/useAuth'
import { createThread as createThreadApi } from '@/services/messaging/messagingApi'
import { listUsers } from '@/api'
import type { Thread } from '@/types/messaging'

interface UserSearchResult {
  user_id: number
  username: string
  realname?: string
}

const props = withDefaults(
  defineProps<{
    existingThreads?: Thread[]
    isFullPage?: boolean
  }>(),
  {
    existingThreads: () => [],
    isFullPage: false,
  }
)

const emit = defineEmits<{
  close: []
  'thread-created': [thread: Thread]
  'open-thread': [thread: Thread]
}>()

const auth = useAuth()

// Reactive state
const chatType = ref<'direct' | 'group'>('direct')
const threadName = ref('')
const searchQuery = ref('')
const searchResults = ref<UserSearchResult[]>([])
const selectedParticipants = ref<UserSearchResult[]>([])
const isSearching = ref(false)
const isCreating = ref(false)
const errorMessage = ref('')

// Computed properties
const canCreate = computed(() => {
  if (chatType.value === 'direct') {
    return selectedParticipants.value.length === 1
  } else {
    return selectedParticipants.value.length >= 2 && threadName.value.trim().length > 0
  }
})

// Methods
watch(searchQuery, (value, _, onCleanup) => {
  const query = value.trim()
  searchResults.value = []
  errorMessage.value = ''
  isSearching.value = !!query
  if (!query) return
  let active = true
  const timer = setTimeout(async () => {
    try {
      const response = await listUsers({ search: query, per_page: 20 })
      if (active)
        searchResults.value = (response.data.users ?? []).filter(
          (user: UserSearchResult) => user.user_id !== auth.state.userId
        )
    } catch {
      if (active) errorMessage.value = t('messaging.error')
    } finally {
      if (active) isSearching.value = false
    }
  }, 300)
  onCleanup(() => {
    active = false
    clearTimeout(timer)
  })
})
const handleUserClick = (user: UserSearchResult) => {
  errorMessage.value = ''
  if (chatType.value === 'direct') {
    selectedParticipants.value = [user]
    createThread()
  } else {
    toggleParticipant(user)
  }
}

const toggleParticipant = (user: UserSearchResult) => {
  if (isParticipantSelected(user.user_id)) {
    removeParticipant(user.user_id)
  } else {
    selectedParticipants.value.push(user)
  }
}

const isParticipantSelected = (userId: number): boolean => {
  return selectedParticipants.value.some((p) => p.user_id === userId)
}

const removeParticipant = (userId: number) => {
  selectedParticipants.value = selectedParticipants.value.filter((p) => p.user_id !== userId)
}

const createThread = async () => {
  if (isCreating.value || !canCreate.value) return

  isCreating.value = true
  errorMessage.value = ''

  try {
    if (chatType.value === 'direct') {
      const user = selectedParticipants.value[0]
      const existingThread = props.existingThreads.find(
        (t) => t.thread_type === 'direct' && t.participants?.some((p) => p.user_id === user.user_id)
      )
      if (existingThread) {
        isCreating.value = false
        emit('open-thread', existingThread)
        return
      }
    }

    const request = {
      thread_type: chatType.value,
      thread_name: chatType.value === 'group' ? threadName.value.trim() : undefined,
      participant_ids: selectedParticipants.value.map((p) => p.user_id),
    }

    const response = await createThreadApi(request)
    emit('thread-created', response)
  } catch {
    errorMessage.value = t('messaging.error')
  } finally {
    isCreating.value = false
  }
}

// Watch for chat type changes to clear participants
watch(chatType, () => {
  selectedParticipants.value = []
  threadName.value = ''
  errorMessage.value = ''
})
</script>
