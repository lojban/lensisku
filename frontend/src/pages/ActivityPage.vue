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
          class="ui-tab max-sm:!px-1.5 max-sm:!text-xs"
          :class="tab.active ? 'ui-tab--active' : 'ui-tab--inactive'"
        >
          <component :is="tab.icon" class="hidden h-5 w-5 sm:block" aria-hidden="true" />
          {{ tab.label }}
        </RouterLink>
      </nav>
    </div>
    <HomePage v-if="search" embedded url-search-mode="dictionary">
      <template
        #before-results="{
          query,
          mode,
          dictionaryCount,
          dictionaryReady,
          languages,
          hasPriorityResults,
        }"
      >
        <ActivitySearchStats
          v-if="mode !== 'comments' && query.trim()"
          :term="query.trim()"
          :languages="languages"
          :dictionary-count="dictionaryCount"
          :dictionary-ready="dictionaryReady"
          :has-priority-results="hasPriorityResults"
          :semantic="mode === 'semantic'"
        />
      </template>
    </HomePage>
    <FeedPageBody v-else>
      <div class="space-y-4">
        <template v-if="news">
          <DiscussionComposer @posted="posted" />
          <NewsActivityFeed :key="refresh" />
        </template>
        <ActivityListing v-else />
      </div>
    </FeedPageBody>
    <div v-if="!search" ref="paginationHost" class="contents" />
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Bell, Clock4, Search } from '@lucide/vue'
import { useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { activitySearchTabQuery } from '@/utils/routeQuery'
import HomePage from '@/pages/HomePage.vue'
import ActivitySearchStats from '@/components/activity/ActivitySearchStats.vue'
import ActivityListing from '@/components/activity/ActivityListing.vue'
import DiscussionComposer from '@/components/activity/DiscussionComposer.vue'
import NewsActivityFeed from '@/components/activity/NewsActivityFeed.vue'
import FeedPageBody from '@/components/layout/FeedPageBody.vue'
import { useFeedPaginationHost } from '@/composables/useFeedPaginationHost'

const paginationHost = useFeedPaginationHost()
const route = useRoute()
const { t } = useI18n()
const search = computed(() => route.query.feed === 'search')
const news = computed(() => route.query.feed === 'news')
// Restore the matching tab's filters when returning from a source link or News.
const previousSearch = ref<typeof route.query>({})
const previousActivity = ref<typeof route.query>({})
watch(
  () => route.query,
  (query) => {
    if (search.value) previousSearch.value = { ...query, scope: 'dictionary' }
    else if (!news.value) previousActivity.value = query
  },
  { immediate: true }
)
const refresh = ref(0)
function posted() {
  refresh.value++
}
const tabs = computed(() => [
  {
    label: t('activityFeed.search'),
    icon: Search,
    active: search.value,
    to: {
      path: route.path,
      query: activitySearchTabQuery(route.query, previousSearch.value),
    },
  },
  {
    label: t('activityFeed.title'),
    icon: Clock4,
    active: !news.value && !search.value,
    to: {
      path: route.path,
      query:
        previousActivity.value.q === route.query.q ? previousActivity.value : { q: route.query.q },
    },
  },
  {
    label: t('recentChanges.news'),
    icon: Bell,
    active: news.value,
    to: { path: route.path, query: { q: route.query.q, feed: 'news' } },
  },
])
</script>
