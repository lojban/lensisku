<template>
  <section class="space-y-4" :aria-label="t('recentChanges.allEvents')">
    <div class="flex flex-wrap items-center gap-2">
      <nav
        class="mr-auto flex rounded-lg border bg-white p-1"
        :aria-label="t('recentChanges.allEvents')"
      >
        <RouterLink
          v-for="feed in modes"
          :key="feed"
          :to="{ path: localePath('/activity'), query: { feed } }"
          :aria-current="mode === feed ? 'page' : 'false'"
          class="rounded-md px-2 py-1 text-sm font-medium"
          :class="mode === feed ? 'bg-blue-100 !text-blue-900' : '!text-gray-600 hover:bg-gray-100'"
        >
          {{ t(feed === 'events' ? 'recentChanges.allEvents' : 'recentChanges.news') }}
        </RouterLink>
      </nav>
      <Button
        tag="router-link"
        :to="localePath('/valsi/add')"
        variant="toolbar"
        class="shrink-0 max-sm:!h-10 max-sm:!w-10 max-sm:!px-0"
        :aria-label="t('fab.addDefinition')"
        :title="t('fab.addDefinition')"
      >
        <DefinitionCreateIcon class="h-4 w-4" aria-hidden="true" />
        <span class="hidden sm:inline">{{ t('fab.addDefinition') }}</span>
      </Button>
      <StartDiscussionButton
        inline
        :aria-expanded="composer?.expanded ?? false"
        @click="composer?.expand()"
      />
    </div>
    <DiscussionComposer ref="composer" @posted="refresh++" />
    <NewsActivityFeed :key="refresh" :mode="mode" />
  </section>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import StartDiscussionButton from './StartDiscussionButton.vue'
import { Button, DefinitionCreateIcon } from '@packages/ui'
import { useLocalePath } from '@/composables/useLocalePath'
import DiscussionComposer from './DiscussionComposer.vue'
import NewsActivityFeed from './NewsActivityFeed.vue'
import type { EventMode } from '@/utils/routeQuery'

defineProps<{ mode: EventMode }>()
const modes = ['events', 'news'] as const
const { t } = useI18n()
const localePath = useLocalePath()
const composer = ref<InstanceType<typeof DiscussionComposer> | null>(null)
const refresh = ref(0)
</script>
