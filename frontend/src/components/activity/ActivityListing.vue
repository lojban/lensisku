<template>
  <div ref="top" class="space-y-4">
    <form
      class="toolbar-panel space-y-2"
      role="search"
      :aria-label="t('activityFeed.filter')"
      @submit.prevent="apply()"
    >
      <div
        class="grid grid-cols-[minmax(0,1fr)_auto_auto] min-[480px]:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] items-center gap-2 sm:flex"
      >
        <ToolbarSelectDropdown
          trigger-class="!w-full max-sm:!gap-1 max-sm:!px-2 max-sm:!text-xs"
          :aria-label="[t('activityFeed.sources'), t(sources[source])].join(', ')"
        >
          <template #icon>
            <span class="hidden min-[380px]:inline-flex"
              ><DefinitionsIcon v-if="source === 'definitions'" class="h-4 w-4" />
              <WaveSourceIcon v-else :source="source === 'discussions' ? 'comments' : source"
            /></span>
          </template>
          <template #label>{{ t(sources[source]) }}</template>
          <ToolbarSelectDropdownItem
            v-for="(label, key) in sources"
            :key="key"
            :aria-pressed="source === key"
            :class="{ 'bg-gray-100': source === key }"
            @click="changeSource(key)"
          >
            <DefinitionsIcon v-if="key === 'definitions'" class="h-4 w-4" aria-hidden="true" />
            <WaveSourceIcon v-else :source="key === 'discussions' ? 'comments' : key" />
            {{ t(label) }}
            <Check v-if="source === key" class="ml-auto h-4 w-4" aria-hidden="true" />
          </ToolbarSelectDropdownItem>
        </ToolbarSelectDropdown>
        <ToolbarSelectDropdown
          trigger-class="!w-full max-sm:!gap-1 max-sm:!px-2 max-sm:!text-xs"
          :aria-label="[t('sort.sortByLabel'), sortLabel(sort)].join(', ')"
        >
          <template #label
            ><ArrowDownUp class="h-4 w-4 min-[480px]:hidden" aria-hidden="true" /><span
              class="hidden min-[480px]:inline"
              >{{ sortLabel(sort) }}</span
            ></template
          >
          <ToolbarSelectDropdownItem
            v-for="key in sorts"
            :key="key"
            :aria-pressed="sort === key"
            :class="{ 'bg-gray-100': sort === key }"
            @click="changeSort(key)"
          >
            {{ sortLabel(key) }}
            <Check v-if="sort === key" class="ml-auto h-4 w-4" aria-hidden="true" />
          </ToolbarSelectDropdownItem>
        </ToolbarSelectDropdown>
        <Button
          variant="toolbar"
          class="col-start-3 !px-2 sm:!px-3"
          :aria-label="t('listing.dates')"
          aria-controls="listing-dates"
          :aria-expanded="datesOpen"
          @click="datesOpen = !datesOpen"
        >
          <CalendarDays class="h-4 w-4" aria-hidden="true" />
          <span class="hidden sm:inline">{{ t('listing.dates') }}</span>
          <ChevronDown
            class="hidden h-4 w-4 sm:inline"
            :class="{ 'rotate-180': datesOpen }"
            aria-hidden="true"
          />
        </Button>
        <div
          v-if="source === 'mail'"
          class="btn-group-forced col-span-full flex sm:ml-auto"
          role="group"
          :aria-label="t('searchForm.modes.messages')"
        >
          <Button
            v-for="view in ['messages', 'threads']"
            :key="view"
            variant="toolbar"
            class="ui-btn--group-item flex-1"
            :aria-pressed="threads === (view === 'threads')"
            @click="apply({ group_by_thread: view === 'threads' ? 'true' : undefined })"
          >
            <Check v-if="threads === (view === 'threads')" class="h-4 w-4" aria-hidden="true" />{{
              t(`listing.${view}`)
            }}
          </Button>
        </div>
      </div>
      <div class="flex items-center gap-2">
        <div class="min-w-0 flex-1">
          <Input
            id="activity-search"
            v-model="draft"
            type="search"
            maxlength="256"
            size="sm"
            :aria-label="t('listing.search')"
            :placeholder="t('listing.search')"
            @search="clearSearch"
          />
        </div>
        <Button type="submit" variant="read" :aria-label="t('activityFeed.search')">
          <Search class="h-4 w-4" aria-hidden="true" />
          <span class="hidden sm:inline">{{ t('activityFeed.search') }}</span>
        </Button>
        <Button
          v-if="term || from || until || draft"
          variant="toolbar"
          :aria-label="t('filters.resetAllFilters')"
          @click="reset"
        >
          <RotateCcw class="h-4 w-4" aria-hidden="true" />
          <span class="hidden sm:inline">{{ t('filters.resetAllFilters') }}</span>
        </Button>
      </div>
      <div
        v-show="datesOpen"
        id="listing-dates"
        class="grid grid-cols-2 gap-2 text-sm text-slate-700"
      >
        <label class="min-w-0"
          >{{ t('listing.from') }}
          <Input
            id="activity-from"
            v-model="start"
            type="date"
            size="sm"
            input-class="!px-2 min-w-0"
            :max="end || '9999-12-31'"
            @change="apply()"
          />
        </label>
        <label class="min-w-0"
          >{{ t('listing.until') }}
          <Input
            id="activity-until"
            v-model="end"
            type="date"
            size="sm"
            input-class="!px-2 min-w-0"
            :min="start || '0001-01-01'"
            max="9999-12-31"
            @change="apply()"
          />
        </label>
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
        class="flex items-center gap-2 rounded-lg bg-white px-3 py-1 text-xs font-medium text-slate-700 sm:text-sm"
      >
        <div
          ref="summary"
          class="mr-auto flex min-h-8 items-center gap-2 whitespace-nowrap tabular-nums"
          tabindex="-1"
        >
          <LoadingSpinner
            v-if="busy && hasLoadedOnce"
            aria-hidden="true"
            variant="inline"
            size="sm"
          />
          <span role="status">{{
            busy
              ? t('activityFeed.loading')
              : t('listing.range', {
                  first: rows.length ? (page - 1) * size + 1 : 0,
                  last: rows.length ? (page - 1) * size + rows.length : 0,
                  total,
                })
          }}</span>
        </div>
        <RouterLink
          v-if="source === 'all' || source === 'comments' || source === 'discussions'"
          class="truncate text-blue-700 hover:underline"
          :to="localePath('/comments/new-thread')"
          >{{ t('creation.startDiscussion') }}</RouterLink
        >
      </div>
      <LoadingSpinner
        v-if="busy && !hasLoadedOnce"
        aria-hidden="true"
        variant="inline"
        class="min-h-[65svh]"
      />
      <!-- Each item is its own card, like RecentChangeItem on the News tab. -->
      <ol
        v-else-if="rows.length"
        class="space-y-3"
        :class="{ 'opacity-60': busy }"
        :aria-busy="busy"
        :inert="busy"
      >
        <li
          v-for="(row, index) in rows"
          :key="row.kind + ':' + row.id"
          class="activity-row comment-item group relative flex items-center gap-3 rounded-lg border bg-white p-3 transition-colors hover:border-blue-300"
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
              <span
                v-if="displayedThreads && row.match_count"
                class="rounded bg-blue-50 px-1.5 text-blue-800"
                >{{ t('listing.matches', { count: row.match_count }) }}</span
              >
              <time v-if="row.at_time" :datetime="row.at_time" class="ml-auto tabular-nums">{{
                formatDateTime(row.at_time)
              }}</time>
            </div>
            <div
              :id="`activity-title-${row.kind}-${row.id}`"
              role="heading"
              aria-level="2"
              class="mt-1 truncate font-semibold text-slate-900 group-hover:text-blue-800"
            >
              <MailSubject v-if="row.source === 'mail' && row.title" :content="row.title" />
              <CommentText
                v-else-if="row.kind === 'comment' && row.title"
                :content="row.title"
                header
              />
              <template v-else>{{ row.title || t('activityFeed.untitled') }}</template>
            </div>
            <div
              v-if="row.excerpt"
              class="activity-preview mt-1 max-h-32 overflow-hidden break-words text-sm text-slate-700 focus-within:max-h-none"
            >
              <p v-if="row.plain">{{ row.excerpt }}</p>
              <WikiContent
                v-else-if="row.source === 'wiki'"
                :content="row.excerpt"
                :eager="index < 5"
                preview
              />
              <MailContent v-else-if="row.source === 'mail'" preview :content="row.excerpt" />
              <DefinitionContent
                v-else-if="row.source === 'definitions'"
                :eager="index < 5"
                :content="row.excerpt"
                :source-tag="row.tag ?? ''"
              />
              <CommentText v-else :content="row.excerpt" />
            </div>
            <!-- Diffs only accompany edits of an existing definition or native wiki page. -->
            <DefinitionDiff
              v-if="row.diff?.changes?.length"
              class="activity-diff"
              :changes="row.diff.changes"
              :source-tag="row.tag ?? ''"
            />
          </div>
          <!-- Keep the row target separate from links in the rendered content. -->
          <RouterLink
            :to="destination(row)"
            :aria-labelledby="`activity-title-${row.kind}-${row.id}`"
            class="activity-target shrink-0 text-slate-400 after:absolute after:inset-0"
          >
            <ChevronRight class="h-4 w-4" aria-hidden="true" />
          </RouterLink>
        </li>
      </ol>
      <p v-else-if="!busy" class="rounded-xl border bg-white p-8 text-center text-slate-600">
        {{ t('activityFeed.empty') }}
      </p>
      <PaginationComponent
        v-if="pages > 1"
        compact
        :current-page="page"
        :total-pages="pages"
        :total="total"
        :per-page="size"
        @prev="goToPage(page - 1)"
        @next="goToPage(page + 1)"
        @jump="goToPage"
      />
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  ArrowDownUp,
  CalendarDays,
  ChevronDown,
  ChevronRight,
  Check,
  RotateCcw,
  Search,
} from '@lucide/vue'
import CommentText from '@/components/CommentText.vue'
import DefinitionContent from '@/components/DefinitionContent.vue'
import DefinitionDiff, { type DiffChange } from '@/components/DefinitionDiff.vue'
import MailSubject from '@/components/MailSubject.vue'
import LoadingSpinner from '@/components/LoadingSpinner.vue'
import MailContent from '@/components/MailContent.vue'
import WikiContent from '@/components/WikiContent.vue'
import PaginationComponent from '@/components/PaginationComponent.vue'
import {
  Button,
  DefinitionsIcon,
  Input,
  ToolbarSelectDropdown,
  ToolbarSelectDropdownItem,
} from '@packages/ui'
import WaveSourceIcon from '@/components/icons/WaveSourceIcon.vue'
import { listActivity, searchWaves } from '@/api'
import { useAuth } from '@/composables/useAuth'
import { useActivityUnread } from '@/composables/useActivityUnread'
import { useDateFormat } from '@/composables/useDateFormat'
import { useLocalePath } from '@/composables/useLocalePath'
import { entryPath } from '@/utils/entryPath'
import { fetchDictionaryPage } from '@/utils/fetchDictionaryPage'
import { combinedFiltersFromQuery, queryStr } from '@/utils/routeQuery'

const sources = {
  all: 'activityFeed.allSources',
  discussions: 'wiki.discussions',
  wiki: 'home.waveSourceWiki',
  mail: 'searchForm.modes.messages',
  comments: 'listing.comments',
  jbotcan: 'home.waveSourceJbotcan',
  freeforums: 'home.waveSourceFreeforums',
  definitions: 'activityFeed.definitions',
} as const
type Source = keyof typeof sources
type Row = {
  source: Exclude<Source, 'all' | 'discussions'>
  plain?: boolean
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
  diff?: { changes?: DiffChange[] } | null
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
const browseSorts = ['newest', 'oldest', 'title', 'reverse']
const sorts = computed(() => {
  if (!term.value.trim() || source.value === 'all') return browseSorts
  if (source.value === 'definitions' && (from.value || until.value)) return browseSorts
  return [
    'relevance',
    ...browseSorts,
    ...(source.value === 'discussions' ? ['reactions', 'replies'] : []),
  ]
})
const sortLabel = (key: string) =>
  browseSorts.includes(key) ? t(`listing.${key}`) : t(`sort.${key}`)
const source = computed<Source>(() => {
  const value =
    queryStr(route.query.wave_source) || queryStr(route.query.source) || queryStr(route.query.feed)
  if (!route.query.wave_source && value === 'discussions') return 'comments'
  return Object.hasOwn(sources, value) ? (value as Source) : 'all'
})
const sort = computed(() => {
  const value = queryStr(route.query.sort_by)
  return sorts.value.includes(value)
    ? value
    : route.query.sort_order === 'asc'
      ? 'oldest'
      : 'newest'
})
const threads = computed(() => source.value === 'mail' && route.query.group_by_thread === 'true')
const term = computed(() => queryStr(route.query.q).slice(0, 256))
const semantic = computed(() => route.query.semantic === 'true')
const ranked = computed(
  () =>
    !!term.value.trim() &&
    (['relevance', 'reactions', 'replies'].includes(sort.value) ||
      (semantic.value && ['wiki', 'mail', 'discussions'].includes(source.value)))
)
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
      ...(source.value === 'definitions' && sort.value === 'relevance' && !('wave_source' in patch)
        ? { ...route.query, page: undefined }
        : {}),
      semantic: semantic.value && draft.value.trim() ? 'true' : undefined,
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
function changeSource(value: string) {
  apply({
    wave_source: value === 'all' ? undefined : value,
    group_by_thread: undefined,
    sort_by:
      value === 'all'
        ? undefined
        : sort.value === 'reactions' || sort.value === 'replies'
          ? 'relevance'
          : sort.value,
    semantic: value === 'all' ? undefined : semantic.value ? 'true' : undefined,
  })
}
function changeSort(value: string) {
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
  void router.push({ query: {} })
}
function pageLink(n: number) {
  return { query: { ...route.query, page: n > 1 ? String(n) : undefined } }
}
function goToPage(n: number) {
  void router.push(pageLink(n))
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
type Hit = { relevance?: { excerpt: string } } & (
  | {
      source: 'comment'
      import_source?: 'jbotcan' | 'freeforums'
      comment: {
        comment_id: number
        thread_id: number
        parent_id?: number
        subject: string
        time?: number
      }
    }
  | { source: 'mail'; message: { id: number; subject: string; cleaned_subject?: string } }
  | { source: 'wiki'; article: { title: string; page_id: number; last_edited?: string } }
)

const emptyFields = {
  at_time: null,
  subject: null,
  match_count: 0,
  thread_id: null,
  parent_id: null,
  langid: null,
  tag: null,
}
function waveRow(hit: Hit): Row {
  const base = { ...emptyFields, plain: true, excerpt: hit.relevance?.excerpt ?? '' }
  if (hit.source === 'comment') {
    const c = hit.comment
    return {
      ...base,
      source: hit.import_source ?? 'comments',
      kind: 'comment',
      id: c.comment_id,
      title: c.subject,
      thread_id: c.thread_id,
      parent_id: c.parent_id ?? null,
    }
  }
  if (hit.source === 'wiki')
    return {
      ...base,
      source: 'wiki',
      kind: 'wiki',
      id: hit.article.page_id,
      title: hit.article.title,
      at_time: hit.article.last_edited ?? null,
    }
  const m = hit.message
  return {
    ...base,
    source: 'mail',
    kind: 'mail',
    id: m.id,
    title: m.subject || m.cleaned_subject || '',
    subject: threads.value ? (m.cleaned_subject ?? null) : null,
  }
}
async function rankedResults(signal: AbortSignal) {
  if (source.value === 'definitions') {
    const { data } = await fetchDictionaryPage({
      filters: combinedFiltersFromQuery(route.query),
      page: page.value,
      perPage: size,
      trimmedSearch: term.value,
      groupByThread: false,
      loggedIn: auth.state.isLoggedIn,
      useSemantic: semantic.value,
      signal,
    })
    const items: Row[] = data.definitions.map(
      (d: {
        definitionid: number
        valsiword?: string
        word?: string
        definition: string
        langid: number
        source_lang_tag?: string
      }) => ({
        ...emptyFields,
        source: 'definitions',
        kind: 'definition',
        id: d.definitionid,
        title: d.valsiword ?? d.word ?? '',
        excerpt: d.definition,
        langid: d.langid,
        tag: d.source_lang_tag ?? null,
      })
    )
    return { data: { version: 1, total: data.total, items } }
  }
  const category = ['wiki', 'mail', 'discussions'].includes(source.value)
    ? source.value
    : 'discussions'
  const { data } = await searchWaves(
    {
      category,
      source: source.value === category ? 'all' : source.value,
      search: term.value,
      semantic: semantic.value,
      threads: threads.value,
      page: page.value,
      per_page: size,
      sort_by:
        sort.value === 'oldest' || sort.value === 'newest'
          ? 'time'
          : sort.value === 'reverse'
            ? 'title'
            : sort.value,
      sort_order: sort.value === 'oldest' || sort.value === 'title' ? 'asc' : 'desc',
      from: boundary(from.value),
      before: boundary(until.value, true),
    },
    signal
  )
  return { data: { version: 1, total: data.total, items: data.items.map(waveRow) } }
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
    source.value === 'definitions' && sort.value === 'relevance'
      ? combinedFiltersFromQuery(route.query)
      : null,
    semantic.value,
    sort.value,
    page.value,
    threads.value,
    term.value,
    from.value,
    until.value,
  ])
)
const retry = ref(0)
const hasLoadedOnce = ref(false)
const busy = ref(true)
onMounted(() => {
  watch(
    [listingKey, () => auth.state.userId, () => auth.state.isLoading, retry],
    async (_, prev, cleanup) => {
      // Never retain another viewer’s rows across sign-in or sign-out.
      if (prev[1] !== auth.state.userId || auth.state.isLoading) {
        hasLoadedOnce.value = false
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
        const { data } = ranked.value
          ? await rankedResults(controller.signal)
          : await listActivity(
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
        hasLoadedOnce.value = true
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
.activity-row :deep(.mathjax-content a),
.activity-preview :deep(a),
.activity-diff :deep(a) {
  @apply relative z-[1];
}
.activity-target:focus-visible::after {
  @apply outline outline-2 -outline-offset-2 outline-blue-700;
}
.activity-preview {
  overflow-wrap: anywhere;
}
.activity-preview :deep(img) {
  @apply max-h-28 max-w-full object-contain;
}
.activity-preview :deep(:is(p, h1, h2, h3, h4, h5, h6):first-child) {
  margin-top: 0 !important;
}
.activity-preview :deep(p:last-child) {
  margin-bottom: 0 !important;
}

:where(a, button, input):focus-visible {
  @apply outline outline-2 outline-offset-2 outline-blue-700;
}
</style>
