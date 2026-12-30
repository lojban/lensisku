<template>
  <div class="feed-page">
    <h1 class="sr-only">{{ mode ? t('recentChanges.allEvents') : t('activityFeed.title') }}</h1>
    <FeedPageBody>
      <template v-if="mode">
        <ActivitySearchStats term="" active="events" />
        <ActivityFeed :mode="mode" />
      </template>
      <ActivityListing v-else />
    </FeedPageBody>
    <div ref="paginationHost" class="contents" />
  </div>
</template>

<script setup lang="ts">
import { eventMode } from '@/utils/routeQuery'
import { computed, watch } from 'vue'
import { rememberEventMode } from '@/composables/useEventMode'
import { useRoute } from 'vue-router'
import { useI18n } from 'vue-i18n'
import ActivityListing from '@/components/activity/ActivityListing.vue'
import ActivitySearchStats from '@/components/activity/ActivitySearchStats.vue'
import ActivityFeed from '@/components/activity/ActivityFeed.vue'
import FeedPageBody from '@/components/layout/FeedPageBody.vue'
import { useFeedPaginationHost } from '@/composables/useFeedPaginationHost'

const paginationHost = useFeedPaginationHost()
const route = useRoute()
const { t } = useI18n()
const mode = computed(() => eventMode(route.query))
watch(mode, rememberEventMode, { immediate: true })
</script>
