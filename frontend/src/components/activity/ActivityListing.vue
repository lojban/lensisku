<template>
  <div ref="top" class="space-y-4">
    <form
      class="toolbar-panel space-y-3"
      role="search"
      :aria-label="t('activityFeed.filter')"
      @submit.prevent="apply()"
    >
      <div class="flex flex-wrap items-end gap-3">
        <label class="min-w-0 flex-1 basis-[40%] text-sm font-medium text-slate-700 sm:basis-0">
          {{ t('activityFeed.sources') }}
          <select class="input-field control" :value="source" @change="changeSource">
            <option v-for="(label, key) in sources" :key="key" :value="key">{{ t(label) }}</option>
          </select>
        </label>
        <label class="min-w-0 flex-1 basis-[40%] text-sm font-medium text-slate-700 sm:basis-0">
          {{ t('sort.sortByLabel') }}
          <select class="input-field control" :value="sort" @change="changeSort">
            <option v-for="key in sorts" :key="key" :value="key">{{ t(`listing.${key}`) }}</option>
          </select>
        </label>
        <div
          v-if="source === 'mail'"
          class="btn-group-forced flex w-full sm:w-auto"
          role="group"
          :aria-label="t('searchForm.modes.messages')"
        >
          <button
            v-for="view in ['messages', 'threads']"
            :key="view"
            type="button"
            class="ui-btn--toolbar ui-btn--group-item flex-1"
            :aria-pressed="threads === (view === 'threads')"
            @click="apply({ group_by_thread: view === 'threads' ? 'true' : undefined })"
          >
            <Check v-if="threads === (view === 'threads')" class="h-4 w-4" aria-hidden="true" />{{
              t(`listing.${view}`)
            }}
          </button>
        </div>
      </div>
      <div class="flex flex-wrap items-center gap-2">
        <div class="flex min-w-0 flex-1 basis-[17rem] items-center gap-2">
          <label class="relative min-w-0 flex-1">
            <Search class="absolute left-3 top-3 h-4 w-4 text-slate-500" aria-hidden="true" />
            <input
              v-model="draft"
              type="search"
              maxlength="256"
              class="input-field control !mt-0 !pl-9"
              :aria-label="t('listing.search')"
              :placeholder="t('listing.search')"
              @search="clearSearch"
            />
          </label>
          <Button type="submit" variant="read" size="lg">
            {{ t('activityFeed.search') }}
          </Button>
        </div>
        <button
          type="button"
          class="ui-btn--toolbar"
          aria-controls="listing-dates"
          :aria-expanded="datesOpen"
          @click="datesOpen = !datesOpen"
        >
          <CalendarDays class="h-4 w-4" aria-hidden="true" />{{ t('listing.dates') }}
          <ChevronDown class="h-4 w-4" :class="{ 'rotate-180': datesOpen }" aria-hidden="true" />
        </button>
        <button
          v-if="term || from || until || draft"
          type="button"
          class="ui-btn--toolbar"
          @click="reset"
        >
          {{ t('filters.resetAllFilters') }}
        </button>
      </div>
      <div
        v-show="datesOpen"
        id="listing-dates"
        class="grid grid-cols-2 gap-3 text-sm text-slate-700"
      >
        <label
          >{{ t('listing.from')
          }}<input
            v-model="start"
            type="date"
            class="input-field control"
            :max="end || '9999-12-31'"
            @change="apply()"
        /></label>
        <label
          >{{ t('listing.until')
          }}<input
            v-model="end"
            type="date"
            class="input-field control"
            :min="start"
            max="9999-12-31"
            @change="apply()"
        /></label>
      </div>
      <p v-if="threads" class="text-sm text-slate-600">{{ t('listing.threadHint') }}</p>
    </form>
    <div v-if="failed" role="alert" class="rounded-lg bg-red-50 p-4 text-red-800">
      {{ t('activityFeed.error') }}
      <button type="button" class="underline" @click="retry++">
        {{ t('activityFeed.retry') }}
      </button>
    </div>
    <template v-else>
      <div
        class="flex flex-wrap items-center gap-2 rounded-lg bg-white px-3 py-1 text-sm font-medium text-slate-700"
      >
        <span ref="summary" role="status" class="mr-auto py-2" tabindex="-1">{{
          busy
            ? t('activityFeed.loading')
            : t('listing.range', {
                first: rows.length ? (page - 1) * size + 1 : 0,
                last: rows.length ? (page - 1) * size + rows.length : 0,
                total,
              })
        }}</span>
        <RouterLink
          v-if="source === 'all' || source === 'comments'"
          class="text-blue-700 hover:underline"
          :to="localePath('/comments/new-thread')"
          >{{ t('creation.startDiscussion') }}</RouterLink
        >
        <nav v-if="pages > 1" :aria-label="t('activityFeed.title')" class="flex gap-1">
          <RouterLink
            v-if="page > 1"
            :to="pageLink(page - 1)"
            :aria-label="t('pagination.previous')"
            ><ChevronLeft class="h-5 w-5"
          /></RouterLink>
          <RouterLink
            v-if="page < pages"
            :to="pageLink(page + 1)"
            :aria-label="t('pagination.next')"
            ><ChevronRight class="h-5 w-5"
          /></RouterLink>
        </nav>
      </div>
      <ol
        v-if="rows.length"
        class="divide-y overflow-hidden rounded-xl border bg-white shadow-sm"
        :class="{ 'opacity-60': busy }"
        :aria-busy="busy"
      >
        <li v-for="row in rows" :key="row.kind + ':' + row.id">
          <RouterLink
            :to="destination(row)"
            class="group flex items-center gap-3 px-3 py-3 hover:bg-blue-50 focus-visible:outline focus-visible:-outline-offset-2 focus-visible:outline-blue-600 sm:px-4"
          >
            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-slate-600">
                <DefinitionsIcon
                  v-if="row.source === 'definitions'"
                  class="h-4 w-4"
                  aria-hidden="true"
                />
                <WaveSourceIcon v-else :source="row.source" />
                <span>{{ t(sources[row.source]) }}</span>
                <span v-if="displayedThreads" class="rounded bg-blue-50 px-1.5 text-blue-800">{{
                  t('listing.matches', { count: row.match_count })
                }}</span>
                <time v-if="row.at_time" :datetime="row.at_time" class="ml-auto tabular-nums">{{
                  formatDateTime(row.at_time)
                }}</time>
              </div>
              <h2 class="mt-1 truncate font-semibold text-slate-900 group-hover:text-blue-800">
                {{ row.title || row.excerpt || t('activityFeed.untitled') }}
              </h2>
              <p
                v-if="row.title && row.excerpt"
                class="line-clamp-2 break-words text-sm text-slate-600"
              >
                {{ row.excerpt }}
              </p>
            </div>
            <ChevronRight class="h-4 w-4 shrink-0 text-slate-400" aria-hidden="true" />
          </RouterLink>
        </li>
      </ol>
      <p v-else-if="!busy" class="rounded-xl border bg-white p-8 text-center text-slate-600">
        {{ t('activityFeed.empty') }}
      </p>
      <nav
        v-if="pages > 1 || page > 1"
        :aria-label="t('listing.pages')"
        class="flex flex-wrap items-center justify-center gap-2 rounded-xl border bg-white p-3 text-sm"
      >
        <RouterLink v-if="page > 1" :to="pageLink(1)" :aria-label="t('listing.first')"
          ><ChevronsLeft class="h-5 w-5"
        /></RouterLink>
        <RouterLink v-if="page > 1" :to="pageLink(page - 1)">{{
          t('pagination.previous')
        }}</RouterLink>
        <form class="flex items-center gap-2" @submit.prevent="jump">
          <input
            :key="page"
            type="number"
            required
            min="1"
            :max="pages"
            name="page"
            :value="page"
            :aria-label="t('listing.pages')"
            class="input-field w-20 text-center"
          />
          <span>/ {{ pages }}</span>
          <button type="submit" class="ui-btn--read">
            {{ t('listing.go') }}
          </button>
        </form>
        <RouterLink v-if="page < pages" :to="pageLink(page + 1)">{{
          t('pagination.next')
        }}</RouterLink>
        <RouterLink v-if="page < pages" :to="pageLink(pages)" :aria-label="t('listing.last')"
          ><ChevronsRight class="h-5 w-5"
        /></RouterLink>
      </nav>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  CalendarDays,
  ChevronDown,
  ChevronRight,
  Check,
  ChevronLeft,
  ChevronsLeft,
  ChevronsRight,
  Search,
} from '@lucide/vue'
import { Button, DefinitionsIcon } from '@packages/ui'
import WaveSourceIcon from '@/components/icons/WaveSourceIcon.vue'
import { listActivity } from '@/api'
import { useAuth } from '@/composables/useAuth'
import { useActivityUnread } from '@/composables/useActivityUnread'
import { useDateFormat } from '@/composables/useDateFormat'
import { useLocalePath } from '@/composables/useLocalePath'
import { entryPath } from '@/utils/entryPath'
import { queryStr } from '@/utils/routeQuery'

const sources = {
  all: 'activityFeed.allSources',
  wiki: 'home.waveSourceWiki',
  mail: 'searchForm.modes.messages',
  comments: 'listing.comments',
  jbotcan: 'home.waveSourceJbotcan',
  freeforums: 'home.waveSourceFreeforums',
  definitions: 'activityFeed.definitions',
} as const
type Source = keyof typeof sources
type Row = {
  source: Exclude<Source, 'all'>
  kind: string
  id: number
  title: string
  excerpt: string
  at_time: string | null
  subject: string | null
  match_count: number
  thread_id: number | null
  parent_id: number | null
  langid: number | null
  tag: string | null
}
const route = useRoute()
const router = useRouter()
const localePath = useLocalePath()
const { t } = useI18n()
const { formatDateTime } = useDateFormat()
const auth = useAuth()
const unread = useActivityUnread()
const top = ref<HTMLElement>()
const summary = ref<HTMLElement>()
const sorts = ['newest', 'oldest', 'title', 'reverse']
const source = computed<Source>(() => {
  const value =
    queryStr(route.query.wave_source) || queryStr(route.query.source) || queryStr(route.query.feed)
  if (value === 'discussions') return 'comments'
  return Object.hasOwn(sources, value) ? (value as Source) : 'all'
})
const sort = computed(() => {
  const value = queryStr(route.query.sort_by)
  return sorts.includes(value) ? value : route.query.sort_order === 'asc' ? 'oldest' : 'newest'
})
const threads = computed(() => source.value === 'mail' && route.query.group_by_thread === 'true')
const term = computed(() => queryStr(route.query.q).slice(0, 256))
const page = computed(() => {
  const n = Number(route.query.page)
  return Number.isSafeInteger(n) && n > 0 && n <= 2147483647 ? n : 1
})
const size = 20
function validDate(value: string) {
  return /^\d{4}-\d{2}-\d{2}$/.test(value) && Number.isFinite(Date.parse(value)) ? value : ''
}
const from = computed(() => validDate(queryStr(route.query.from)))
const until = computed(() => validDate(queryStr(route.query.until)))
const draft = ref(term.value)
const start = ref(from.value)
const end = ref(until.value)
const datesOpen = ref(!!start.value || !!end.value)
watch(
  () => route.fullPath,
  () => {
    draft.value = term.value
    start.value = from.value
    end.value = until.value
    if (start.value || end.value) datesOpen.value = true
  }
)
function boundary(value: string, next = false) {
  if (!value) return undefined
  const d = new Date(value + 'T00:00:00')
  if (next) d.setDate(d.getDate() + 1)
  return d.toISOString()
}
function apply(patch: Record<string, string | undefined> = {}) {
  if (start.value && end.value && start.value > end.value) {
    top.value?.querySelector('form')?.reportValidity()
    return
  }
  void router.push({
    query: {
      wave_source: source.value === 'all' ? undefined : source.value,
      group_by_thread: threads.value ? 'true' : undefined,
      sort_by: sort.value === 'newest' ? undefined : sort.value,
      q: draft.value.trim() || undefined,
      from: start.value || undefined,
      until: end.value || undefined,
      ...patch,
    },
  })
}
function changeSource(event: Event) {
  const value = (event.target as HTMLSelectElement).value
  apply({ wave_source: value === 'all' ? undefined : value, group_by_thread: undefined })
}
function changeSort(event: Event) {
  const value = (event.target as HTMLSelectElement).value
  apply({ sort_by: value === 'newest' ? undefined : value })
}
function clearSearch() {
  if (!draft.value) apply()
}
function reset() {
  draft.value = ''
  start.value = ''
  end.value = ''
  datesOpen.value = false
  apply()
}
function pageLink(n: number) {
  return { query: { ...route.query, page: n > 1 ? String(n) : undefined } }
}
function jump(event: Event) {
  const value = new FormData(event.target as HTMLFormElement).get('page')
  void router.push(pageLink(Number(value)))
}
function destination(row: Row) {
  const highlight = displayedTerm.value || undefined
  if (row.source === 'mail')
    return {
      path: localePath(
        row.subject ? '/thread/' + encodeURIComponent(row.subject) : '/message/' + row.id
      ),
      query: { highlight },
    }
  if (row.source === 'wiki')
    return { path: localePath('/wiki/' + encodeURIComponent(row.title.replace(/ /g, '_'))) }
  if (row.source === 'definitions')
    return {
      path: localePath(entryPath(row.title, row.tag ?? undefined)),
      query: { highlight_definition_id: row.id, langid: row.langid },
    }
  return {
    path: localePath('/comments'),
    query: { thread_id: row.thread_id, comment_id: row.parent_id ?? undefined, scroll_to: row.id },
  }
}
const rows = ref<Row[]>([])
const displayedThreads = ref(false)
const displayedTerm = ref('')
const total = ref(0)
const pages = computed(() => Math.max(1, Math.ceil(total.value / size)))
const failed = ref(false)
// Hash links and unrelated query parameters do not change the listing.
const listingKey = computed(() =>
  JSON.stringify([
    source.value,
    sort.value,
    page.value,
    threads.value,
    term.value,
    from.value,
    until.value,
  ])
)
const retry = ref(0)
const busy = ref(true)
onMounted(() => {
  watch(
    [listingKey, () => auth.state.userId, () => auth.state.isLoading, retry],
    async (_, prev, cleanup) => {
      // Never retain another viewer’s rows across sign-in or sign-out.
      if (prev[1] !== auth.state.userId || auth.state.isLoading) {
        rows.value = []
        total.value = 0
      }
      failed.value = false
      busy.value = true
      if (auth.state.isLoading) return
      const controller = new AbortController()
      cleanup(() => controller.abort())
      if (prev.length && prev[0] !== listingKey.value) {
        top.value?.closest('.feed-page__body')?.scrollTo({ top: 0 })
        if (!top.value?.querySelector('form[role=search]')?.contains(document.activeElement))
          summary.value?.focus({ preventScroll: true })
      }
      try {
        const { data } = await listActivity(
          {
            source: source.value,
            sort: sort.value,
            page: page.value,
            per_page: size,
            threads: threads.value,
            search: term.value || undefined,
            from: boundary(from.value),
            before: boundary(until.value, true),
          },
          controller.signal
        )
        if (controller.signal.aborted) return
        if (data.version !== 1) {
          failed.value = true
          return
        }
        total.value = data.total
        if (page.value > pages.value) {
          await router.replace(pageLink(pages.value))
          return
        }
        displayedThreads.value = threads.value
        displayedTerm.value = term.value
        rows.value = data.items
        if (
          source.value === 'all' &&
          page.value === 1 &&
          sort.value === 'newest' &&
          !term.value &&
          !from.value &&
          !until.value
        )
          void unread.markLatest()
      } catch {
        if (!controller.signal.aborted) failed.value = true
      } finally {
        if (!controller.signal.aborted) busy.value = false
      }
    },
    { immediate: true }
  )
})
</script>

<style scoped>
.control {
  @apply mt-1 block !h-10 w-full min-w-0 font-normal;
}
nav a {
  @apply inline-flex min-h-9 min-w-9 items-center justify-center rounded-lg px-2 text-blue-700 hover:bg-blue-50;
}
:where(a, button, input, select):focus-visible {
  @apply outline outline-2 outline-offset-2 outline-blue-700;
}
</style>
