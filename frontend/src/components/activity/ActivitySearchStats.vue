<template>
  <TabBar class="source-strip" :label="t('activityFeed.sources')">
    <TabButton
      v-for="item in links"
      :key="item.key"
      :to="item.to"
      :active="item.active"
      :label="item.label"
      :icon="item.icon"
      :count="item.key === 'events' ? undefined : (item.count?.toLocaleString(locale) ?? '')"
      :count-loading="item.count == null && loadingCount(item.key, item.active)"
      :menu-label="t('wiki.discussions')"
    >
      <template v-if="item.key === 'discussions'" #menu>
        <ToolbarSelectDropdownItem
          v-for="(label, key) in forums"
          :key="key"
          :aria-pressed="active === key"
          @click="router.push(target(key))"
        >
          <WaveSourceIcon :source="key === 'discussions' ? 'all' : key" />
          {{ t(label) }}
        </ToolbarSelectDropdownItem>
      </template>
    </TabButton>
  </TabBar>
  <div v-if="failed" role="alert" class="rounded-lg bg-white p-2 text-sm">
    {{ t('activityFeed.error') }}
    <button class="underline" @click="retry++">{{ t('activityFeed.retry') }}</button>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Bell, MessagesSquare } from '@lucide/vue'
import {
  DefinitionsIcon,
  TabBar,
  TabButton,
  ToolbarSelectDropdownItem,
  WikisIcon,
} from '@packages/ui'
import WaveSourceIcon from '@/components/icons/WaveSourceIcon.vue'
import {
  activityResultQuery,
  combinedFiltersFromQuery,
  eventMode,
  type SearchSource,
} from '@/utils/routeQuery'
import { fetchDictionaryPage } from '@/utils/fetchDictionaryPage'
import { preferredEventMode } from '@/composables/useEventMode'
import { useLocalePath } from '@/composables/useLocalePath'
import { useLastSourceCounts, useTopbarDraft } from '@/composables/useTopbarSearch'
import { defaultFilterLanguageTags } from '@/config/locales'
import { getLanguages, listActivity, searchWaves } from '@/api'
import { useAuth } from '@/composables/useAuth'

const forums = {
  discussions: 'activityFeed.allSources',
  comments: 'activityFeed.native',
  jbotcan: 'home.waveSourceJbotcan',
  freeforums: 'home.waveSourceFreeforums',
  mail: 'searchForm.modes.messages',
} as const
const sources = [
  { key: 'events', label: 'nav.news', icon: Bell },
  { key: 'dictionary', label: 'entryPage.dictionary', icon: DefinitionsIcon },
  { key: 'discussions', label: 'wiki.discussions', icon: MessagesSquare },
  { key: 'wiki', label: 'activityFeed.wiki', icon: WikisIcon },
] as const
const props = defineProps<{
  term: string
  active?: SearchSource | 'events'
  dictionaryCount?: number
  activeCount?: number
  activeLoading?: boolean
  semantic?: boolean
  rankedCounts?: Record<string, number>
  from?: string
  before?: string
  threads?: boolean
}>()
const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()
const localePath = useLocalePath()
const auth = useAuth()
const counts = ref<Record<string, number>>({})
const mixed = ref<Record<string, number>>({})
const dictionary = ref<number>()
const failed = ref(false)
const loadingTotals = ref(true)
const retry = ref(0)
const activity = computed(
  () => route.path.replace(/\/$/, '') === localePath('/activity') && !eventMode(route.query)
)
const draft = useTopbarDraft()
const linkTerm = computed(() => draft?.value?.trim() ?? props.term)
// Match prerendered links until mount, then resolve the same filters for the link and badge.
const mounted = ref(false)
function sourceQuery(scope: SearchSource, term: string) {
  return activityResultQuery(
    scope,
    term,
    props.semantic,
    activity.value ? route.query : undefined,
    mounted.value
  )
}
function target(scope: SearchSource) {
  return {
    path: localePath(scope === 'dictionary' ? '/' : '/activity'),
    query: sourceQuery(scope, linkTerm.value),
  }
}
// A selected discussion source supplies its own total. Only Wiki needs a separate
// browse count in that case, so avoid scanning and grouping the archive twice.
const countScope = computed(() =>
  props.active === 'wiki'
    ? 'discussions'
    : props.active && Object.hasOwn(forums, props.active)
      ? 'wiki'
      : 'all'
)
const useRanking = computed(
  () =>
    !!props.term &&
    (!activity.value ||
      props.semantic ||
      !['newest', 'oldest', 'title', 'reverse'].includes(String(route.query.sort_by)))
)
function loadingCount(key: (typeof sources)[number]['key'], active: boolean) {
  if (key === 'events') return false
  if (active && (activity.value || key === 'dictionary')) return props.activeLoading
  if (key !== 'dictionary' && useRanking.value && props.rankedCounts) return props.activeLoading
  return loadingTotals.value
}

function countFor(key: (typeof sources)[number]['key'], active: boolean) {
  if (active && activity.value) return props.activeCount
  if (key === 'dictionary')
    return props.active === 'dictionary' ? props.dictionaryCount : dictionary.value
  if (!useRanking.value) return mixed.value[key]
  return (props.rankedCounts ?? counts.value)[key]
}

const freshLinks = computed(() =>
  sources.map(({ key, label, icon }) => {
    if (key === 'events') {
      return {
        key,
        icon,
        label: t(label),
        active: props.active === key,
        count: undefined,
        to: { path: localePath('/activity'), query: { feed: preferredEventMode.value } },
      }
    }
    const forum =
      key === 'discussions' && props.active && Object.hasOwn(forums, props.active)
        ? (props.active as keyof typeof forums)
        : undefined
    const active = key === props.active || !!forum
    const count = countFor(key, active)
    return {
      key,
      icon,
      countKey: forum ?? key,
      active,
      label: t(forum && forum !== 'discussions' ? forums[forum] : label),
      count,
      to:
        active &&
        key === props.active &&
        linkTerm.value === props.term &&
        !(activity.value && key === 'dictionary')
          ? route.fullPath
          : target(key),
    }
  })
)

const previous = useLastSourceCounts()
watch(
  freshLinks,
  (items) => {
    for (const item of items) {
      if (item.countKey && item.count != null) previous.set(item.countKey, item.count)
    }
  },
  { immediate: true }
)
const links = computed(() =>
  freshLinks.value.map((item) =>
    item.countKey && item.count == null ? { ...item, count: previous.get(item.countKey) } : item
  )
)

async function dictionaryTotal(signal: AbortSignal) {
  const query = sourceQuery('dictionary', props.term)
  const filters = combinedFiltersFromQuery(query)
  if (!filters.selectedLanguages.length) {
    const { data } = await getLanguages()
    if (signal.aborted) return
    filters.selectedLanguages = data
      .filter((l: { tag: string }) =>
        (defaultFilterLanguageTags as readonly string[]).includes(l.tag)
      )
      .map((l: { id: number }) => l.id)
  }
  const { data } = await fetchDictionaryPage({
    filters,
    page: 1,
    perPage: 10,
    trimmedSearch: props.term,
    groupByThread: false,
    loggedIn: auth.state.isLoggedIn,
    useSemantic: filters.isSemantic && !!props.term.trim(),
    signal,
  })
  if (!signal.aborted) dictionary.value = data.total
}
async function mixedTotals(signal: AbortSignal) {
  const { data } = await listActivity(
    {
      source: countScope.value,
      threads: props.threads,
      counts_only: true,
      per_page: 1,
      search: props.term.slice(0, 256) || undefined,
      from: props.from,
      before: props.before,
    },
    signal
  )
  if (signal.aborted) return
  if (data.version !== 1) throw new Error('Unsupported listing version')
  mixed.value =
    countScope.value === 'all' ? (data.source_counts ?? {}) : { [countScope.value]: data.total }
}

onMounted(() => {
  mounted.value = true
  watch(
    [
      () => props.term,
      () => props.semantic,
      () => auth.state.userId,
      () => auth.state.isLoading,
      retry,
      () => props.from,
      () => props.before,
      () => props.threads,
      () => props.rankedCounts !== undefined,
      () => props.active === 'dictionary',
      countScope,
      useRanking,
    ],
    async (_, __, cleanup) => {
      loadingTotals.value = true
      failed.value = false
      counts.value = {}
      mixed.value = {}
      dictionary.value = undefined
      if (auth.state.isLoading) return
      const controller = new AbortController()
      const { signal } = controller
      cleanup(() => controller.abort())
      const requests: Promise<void>[] = []
      if (props.active !== 'dictionary') requests.push(dictionaryTotal(signal))
      if (!useRanking.value) requests.push(mixedTotals(signal))
      if (useRanking.value && !props.rankedCounts)
        requests.push(
          searchWaves(
            {
              search: props.term,
              category: 'dictionary',
              semantic: props.semantic,
              from: props.from,
              before: props.before,
              threads: props.threads,
            },
            signal
          ).then(({ data }) => {
            if (!signal.aborted)
              counts.value = { discussions: 0, wiki: 0, mail: 0, ...data.source_counts }
          })
        )
      const results = await Promise.allSettled(requests)
      if (signal.aborted) return
      loadingTotals.value = false
      failed.value = results.some((result) => result.status === 'rejected')
    },
    { immediate: true }
  )
})
</script>

<style scoped>
.source-strip {
  grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1.36fr) minmax(0, 0.8fr);
}
@media (width < 1024px) {
  .source-strip {
    grid-template-columns: repeat(4, minmax(0, auto));
  }
}
@media (width < 400px) {
  .source-strip {
    grid-auto-flow: row;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}
</style>
