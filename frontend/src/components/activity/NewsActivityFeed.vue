<template>
  <div class="space-y-3">
    <div
      v-if="loading && !rows.length"
      class="min-h-screen space-y-3"
      role="status"
      :aria-label="t('activityFeed.loading')"
    >
      <SkeletonActivityItem v-for="n in 3" :key="n" />
    </div>
    <ActivityChanges
      v-else-if="!error || rows.length"
      :grouped-changes="groupedChanges"
      :format-date="formatDate"
    />

    <div
      v-if="error"
      class="rounded-lg border border-red-100 bg-red-50 p-4 text-sm text-red-800"
      role="alert"
    >
      <p>{{ t('activityFeed.error') }}</p>
      <button type="button" class="mt-2 underline" @click="load(!!cursor)">
        {{ t('activityFeed.retry') }}
      </button>
    </div>
    <div v-else-if="rows.length" class="text-center py-3">
      <Button v-if="cursor" variant="neutral" :disabled="loading" @click="load(true)">
        {{ loading ? t('activityFeed.loading') : t('activityFeed.loadMore') }}
      </Button>
      <p v-else-if="!loading" class="text-sm text-gray-500">{{ t('activityFeed.end') }}</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { Button } from '@packages/ui'
import { getRecentChanges } from '@/api'
import { useAuth } from '@/composables/useAuth'
import ActivityChanges from '@/components/activity/ActivityChanges.vue'
import SkeletonActivityItem from '@/components/activity/SkeletonActivityItem.vue'
import { useDateFormat } from '@/composables/useDateFormat'
import { useNewsUnread } from '@/composables/useNewsUnread'
import { useI18n } from 'vue-i18n'
import type { EventMode } from '@/utils/routeQuery'

const props = defineProps<{ mode: EventMode }>()
type ChangeRow = { event_id?: string; time: number; [key: string]: unknown }
const { t } = useI18n()
const { formatDate } = useDateFormat()
const { markNewsOpened } = useNewsUnread()
const auth = useAuth()
const rows = ref<ChangeRow[]>([])
const cursor = ref<string | null>(null)
/** Start true so the first paint shows skeletons instead of an empty flash (CLS). */
const loading = ref(true)
const error = ref(false)
let controller: AbortController | undefined

const groupedChanges = computed(() => {
  const groups = new Map<string, { date: Date; changes: ChangeRow[] }>()
  for (const row of rows.value) {
    const date = new Date(row.time * 1000)
    const key = `${date.getFullYear()}-${date.getMonth()}-${date.getDate()}`
    const group = groups.get(key) ?? { date, changes: [] }
    group.changes.push(row)
    groups.set(key, group)
  }
  return [...groups.values()].sort((a, b) => b.date.getTime() - a.date.getTime())
})

async function load(append = false) {
  if (append && (loading.value || !cursor.value)) return
  controller?.abort()
  controller = new AbortController()
  const request = controller
  loading.value = true
  error.value = false
  try {
    const response = await getRecentChanges(
      {
        limit: 20,
        ...(props.mode === 'events'
          ? { view: 'feed', types: 'comment,definition,valsi,message,wiki' }
          : { types: 'news' }),
        ...(append && cursor.value ? { after: cursor.value } : {}),
      },
      request.signal
    )
    if (request !== controller || request.signal.aborted) return
    const incoming = (response.data.changes ?? []) as ChangeRow[]
    const rowKey = (row: ChangeRow) =>
      row.event_id ??
      `${row.time}:${row.change_type}:${row.word}:${row.comment_id ?? ''}:${row.version_id ?? ''}`
    const seen = new Set(append ? rows.value.map(rowKey) : [])
    rows.value = [
      ...(append ? rows.value : []),
      ...incoming.filter((row) => {
        const key = rowKey(row)
        if (seen.has(key)) return false
        seen.add(key)
        return true
      }),
    ]
    cursor.value = response.data.next_cursor ?? null
    if (props.mode === 'news') markNewsOpened()
  } catch {
    if (request === controller && !request.signal.aborted) error.value = true
  } finally {
    if (request === controller) loading.value = false
  }
}

function reload() {
  controller?.abort()
  controller = undefined
  rows.value = []
  cursor.value = null
  error.value = false
  void load()
}

watch(
  [() => props.mode, () => auth.state.userId, () => auth.state.isLoading],
  () => {
    if (auth.state.isLoading) return
    reload()
  },
  { immediate: true }
)
onBeforeUnmount(() => controller?.abort())
</script>
