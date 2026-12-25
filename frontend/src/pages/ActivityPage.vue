<template>
  <div class="feed-page">
    <h1 class="sr-only">{{ t('activityFeed.title') }}</h1>
    <div class="feed-page__header feed-page__header--tabs">
      <nav class="ui-tab-strip" :aria-label="t('activityFeed.title')">
        <RouterLink
          v-for="tab in tabs"
          :key="tab.label"
          :to="tab.to"
          :aria-current="tab.active ? 'page' : undefined"
          class="ui-tab"
          :class="tab.active ? 'ui-tab--active' : 'ui-tab--inactive'"
        >
          <component :is="tab.icon" class="h-5 w-5" aria-hidden="true" />
          {{ tab.label }}
        </RouterLink>
      </nav>
    </div>
    <FeedPageBody>
      <div class="space-y-4 pb-8">
        <template v-if="news">
          <DiscussionComposer @posted="posted" />
          <NewsActivityFeed :key="refresh" />
        </template>
        <ActivityListing v-else />
      </div>
    </FeedPageBody>
    <div ref="paginationHost" class="contents" />
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { Bell, Clock4 } from '@lucide/vue'
import { useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import ActivityListing from '@/components/activity/ActivityListing.vue'
import DiscussionComposer from '@/components/activity/DiscussionComposer.vue'
import NewsActivityFeed from '@/components/activity/NewsActivityFeed.vue'
import FeedPageBody from '@/components/layout/FeedPageBody.vue'
import { useSeoHead } from '@/composables/useSeoHead'
import { useFeedPaginationHost } from '@/composables/useFeedPaginationHost'

const paginationHost = useFeedPaginationHost()
const route = useRoute()
const { t } = useI18n()
useSeoHead({ title: () => t('activityFeed.title') })
const news = computed(() => route.query.feed === 'news')
const refresh = ref(0)
function posted() {
  refresh.value++
}
const tabs = computed(() => [
  {
    label: t('activityFeed.title'),
    icon: Clock4,
    active: !news.value,
    to: { path: route.path, query: { ...route.query, feed: undefined } },
  },
  {
    label: t('recentChanges.news'),
    icon: Bell,
    active: news.value,
    to: { path: route.path, query: { ...route.query, feed: 'news' } },
  },
])
</script>
