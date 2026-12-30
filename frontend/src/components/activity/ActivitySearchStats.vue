<template>
  <nav
    class="source-strip mb-3 grid gap-1 rounded-xl border border-gray-200 bg-white p-1"
    :aria-label="t('activityFeed.sources')"
  >
    <div
      v-for="item in links"
      :key="item.key"
      class="flex min-w-0 items-center rounded-lg"
      :class="item.active ? 'bg-blue-700 text-white' : 'bg-gray-50 text-gray-700 hover:bg-blue-50'"
    >
      <RouterLink
        :to="item.to"
        :aria-current="item.active ? 'page' : 'false'"
        class="source-link flex min-h-10 min-w-0 flex-1 items-center justify-center gap-1 rounded-lg px-1 text-xs font-medium !text-inherit sm:text-sm"
        :title="item.label"
      >
        <component :is="item.icon" aria-hidden="true" class="size-5 shrink-0 lg:hidden" />
        <span class="sr-only lg:not-sr-only lg:truncate">{{ item.label }}</span>
        <span
          v-if="item.key !== 'events'"
          class="h-4 w-[8ch] shrink-0 rounded bg-white text-center text-xs tabular-nums text-blue-900"
          :class="{ invisible: item.count == null }"
          >{{ item.count?.toLocaleString(locale) }}</span
        >
      </RouterLink>
      <ToolbarSelectDropdown v-if="item.key === 'discussions'">
        <template #trigger="{ open }">
          <button
            type="button"
            class="flex h-10 w-9 items-center justify-center rounded-r-lg border-l border-current/20"
            :aria-label="t('wiki.discussions')"
            aria-haspopup="menu"
            :aria-expanded="open"
          >
            <ChevronDown class="h-4 w-4" aria-hidden="true" />
          </button>
        </template>
        <ToolbarSelectDropdownItem
          v-for="(label, key) in forums"
          :key="key"
          :aria-pressed="active === key"
          @click="router.push(target(key))"
        >
          <WaveSourceIcon :source="key === 'discussions' ? 'all' : key" />
          {{ t(label) }}
          <Check v-if="active === key" class="ml-auto h-4 w-4" aria-hidden="true" />
        </ToolbarSelectDropdownItem>
      </ToolbarSelectDropdown>
    </div>
  </nav>
  <h2 v-if="heading" class="page-section-title mb-3 lg:hidden">
    {{ heading }}
  </h2>
  <div v-if="failed" role="alert" class="rounded-lg bg-white p-2 text-sm">
    {{ t('activityFeed.error') }}
    <button class="underline" @click="retry++">{{ t('activityFeed.retry') }}</button>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Bell, Check, ChevronDown, MessagesSquare } from '@lucide/vue'
import {
  DefinitionsIcon,
  ToolbarSelectDropdown,
  ToolbarSelectDropdownItem,
  WikisIcon,
} from '@packages/ui'
import WaveSourceIcon from '@/components/icons/WaveSourceIcon.vue'
import {
  activityResultQuery,
  combinedFiltersFromQuery,
  eventMode,
  restorableHomeQuery,
  type SearchSource,
} from '@/utils/routeQuery'
import { fetchDictionaryPage } from '@/utils/fetchDictionaryPage'
import { preferredEventMode } from '@/composables/useEventMode'
import { useLocalePath } from '@/composables/useLocalePath'
import { useTopbarDraft } from '@/composables/useTopbarSearch'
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
  heading?: string
  active?: SearchSource | 'events'
  dictionaryCount?: number
  activeCount?: number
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
const retry = ref(0)
const activity = computed(
  () => route.path.replace(/\/$/, '') === localePath('/activity') && !eventMode(route.query)
)
const draft = useTopbarDraft()
const linkTerm = computed(() => draft?.value?.trim() ?? props.term)
function target(scope: SearchSource) {
  return {
    path: localePath(scope === 'dictionary' ? '/' : '/activity'),
    query: activityResultQuery(
      scope,
      linkTerm.value,
      props.semantic,
      activity.value ? route.query : undefined
    ),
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
function countFor(key: (typeof sources)[number]['key'], active: boolean) {
  if (active && activity.value) return props.activeCount
  if (key === 'dictionary')
    return props.active === 'dictionary' ? props.dictionaryCount : dictionary.value
  if (!useRanking.value) return mixed.value[key]
  return (props.rankedCounts ?? counts.value)[key]
}

const links = computed(() =>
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

async function dictionaryTotal(signal: AbortSignal) {
  const filters = combinedFiltersFromQuery(restorableHomeQuery({}) ?? {})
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
    useSemantic: props.semantic,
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
      if (!signal.aborted) failed.value = results.some((result) => result.status === 'rejected')
    },
    { immediate: true }
  )
})
</script>

<style scoped>
.source-strip {
  grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1.36fr) minmax(0, 0.8fr);
}
@media (max-width: 539px) {
  .source-strip {
    grid-template-columns: minmax(0, 0.8fr) minmax(0, 1fr) minmax(0, 1.5fr) minmax(0, 1fr);
  }
  .source-strip button {
    width: 1.75rem;
  }
  .source-link {
    padding-inline: 0.125rem;
    flex-direction: column;
    gap: 0;
  }
  .source-link > span {
    max-width: 100%;
  }
}
</style>
