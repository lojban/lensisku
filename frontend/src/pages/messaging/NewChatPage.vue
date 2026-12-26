<template>
  <div class="new-chat-page h-full flex flex-col bg-gray-50">
    <!-- Header -->
    <header class="bg-white border-b border-gray-200 px-4 py-3 sm:px-6">
      <div class="flex items-center space-x-3">
        <Button
          variant="neutral"
          class="p-2 text-gray-600 hover:text-gray-900 hover:bg-gray-100 rounded-full"
          @click="router.push(localePath('/messages'))"
        >
          <span class="sr-only">{{ t('messaging.inbox') }}</span
          ><ArrowLeft class="h-5 w-5" />
        </Button>
        <h1 class="text-lg font-semibold text-gray-900">{{ t('messaging.new') }}</h1>
      </div>
    </header>

    <!-- Content -->
    <main class="flex-1 overflow-hidden">
      <NewChatModal
        :is-full-page="true"
        :existing-threads="[]"
        @close="router.push(localePath('/messages'))"
        @thread-created="openChat"
        @open-thread="openChat"
      />
    </main>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
import { useSeoHead } from '@/composables/useSeoHead'

import { useLocalePath } from '@/composables/useLocalePath'
const localePath = useLocalePath()
useSeoHead({ title: () => t('messaging.new'), robots: 'noindex, nofollow' })
import { Button } from '@packages/ui'
import { useRouter } from 'vue-router'
import { ArrowLeft } from '@lucide/vue'
import NewChatModal from '@/components/messaging/chat/NewChatModal.vue'
import type { Thread } from '@/types/messaging'

const router = useRouter()

const openChat = (thread: Thread) => {
  router.push(localePath(`/messages/${thread.thread_id}`))
}
</script>
