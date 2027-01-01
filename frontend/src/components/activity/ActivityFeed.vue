<template>
  <section class="space-y-4" :aria-label="t('recentChanges.allEvents')">
    <SourceTitle>
      <template #title>{{ t('nav.news') }}</template>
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
    <ActivityFilterPanel
      :label="t('nav.news')"
      :active="mode"
      :views="views"
      @select="router.push({ path: localePath('/activity'), query: { feed: $event } })"
    />
    <NewsActivityFeed :key="refresh" :mode="mode" />
  </section>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import ActivityFilterPanel from './ActivityFilterPanel.vue'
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
const router = useRouter()
const localePath = useLocalePath()
const views = computed(() =>
  modes.map((feed) => ({
    key: feed,
    label: t(feed === 'events' ? 'recentChanges.allEvents' : 'recentChanges.news'),
  }))
)
const composer = ref<InstanceType<typeof DiscussionComposer> | null>(null)
const refresh = ref(0)
</script>
