<template>
  <section class="space-y-4" :aria-label="t('recentChanges.allEvents')">
    <SourceTitle>
      <template #selector>
        <nav
          class="ui-choice-group mr-auto flex max-w-full rounded-lg border bg-white p-1"
          :aria-label="t('recentChanges.allEvents')"
        >
          <RouterLink
            v-for="feed in modes"
            :key="feed"
            :to="{ path: localePath('/activity'), query: { feed } }"
            :aria-current="mode === feed ? 'page' : 'false'"
            class="source-title ui-choice-link min-w-0 rounded-md px-2 sm:py-1 text-center [overflow-wrap:anywhere]"
            :class="mode === feed ? 'bg-blue-100' : 'hover:bg-gray-100'"
          >
            {{ t(feed === 'events' ? 'recentChanges.allEvents' : 'recentChanges.news') }}
          </RouterLink>
        </nav>
      </template>
      <div class="page-header-actions ml-auto">
        <Button
          tag="router-link"
          :to="localePath('/valsi/add')"
          variant="toolbar"
          class="compact-toolbar-action"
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
    </SourceTitle>
    <DiscussionComposer ref="composer" @posted="refresh++" />
    <NewsActivityFeed :key="refresh" :mode="mode" />
  </section>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import SourceTitle from './SourceTitle.vue'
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
