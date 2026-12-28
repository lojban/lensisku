<template>
  <nav
    v-if="links.length"
    :aria-label="t('activityFeed.sources')"
    class="mb-3 flex flex-wrap gap-1 rounded-lg border border-blue-100 bg-white p-1"
  >
    <RouterLink
      v-for="{ key, count, label } in links"
      :key="key"
      :to="target(key)"
      class="flex min-h-11 min-w-0 grow items-center gap-1 rounded-md px-2 text-xs font-medium sm:gap-2 sm:text-sm"
      :class="
        key === 'dictionary'
          ? 'bg-blue-700 text-white'
          : 'bg-blue-50 text-blue-800 hover:bg-blue-100'
      "
    >
      <span class="truncate">{{ t(label) }}</span>
      <span
        v-if="count > 0"
        class="ml-auto rounded bg-white px-1.5 py-0.5 font-semibold tabular-nums text-blue-900"
        >{{ count.toLocaleString() }}</span
      >
    </RouterLink>
  </nav>
  <div v-if="failed" role="alert" class="rounded-lg bg-white p-2 text-sm">
    {{ t('activityFeed.error') }}
    <button class="underline" @click="retry++">{{ t('activityFeed.retry') }}</button>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { activityResultQuery } from '@/utils/routeQuery'
import { searchWaves } from '@/api'
import { useAuth } from '@/composables/useAuth'
const sources = [
  { key: 'dictionary', label: 'entryPage.dictionary' },
  { key: 'discussions', label: 'wiki.discussions' },
  { key: 'wiki', label: 'activityFeed.wiki' },
  { key: 'mail', label: 'searchForm.modes.messages' },
] as const
type Scope = (typeof sources)[number]['key']
const props = defineProps<{
  term: string
  languages: number[]
  dictionaryCount: number
  dictionaryReady: boolean
  hasPriorityResults: boolean
  semantic: boolean
}>()
const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const auth = useAuth()
const counts = ref<Record<string, number>>({})
const best = ref<Scope>()
const busy = ref(true)
const failed = ref(false)
const retry = ref(0)
const links = computed(() =>
  sources
    .map((source) => ({
      ...source,
      count: source.key === 'dictionary' ? props.dictionaryCount : (counts.value[source.key] ?? 0),
    }))
    .filter((link) => link.count > 0)
)
function target(scope: Scope) {
  return {
    query: activityResultQuery(scope, props.term, props.semantic, route.query, props.languages),
  }
}
// Never override an explicit choice, even if a filter removes every match.
watch(
  () => [
    props.dictionaryReady,
    props.dictionaryCount,
    props.hasPriorityResults,
    busy.value,
    best.value,
    route.query.scope,
  ],
  () => {
    if (
      !busy.value &&
      !route.query.scope &&
      props.dictionaryReady &&
      !props.dictionaryCount &&
      !props.hasPriorityResults &&
      best.value &&
      counts.value[best.value]
    )
      void router.replace(target(best.value))
  }
)
onMounted(() => {
  watch(
    [
      () => props.term,
      () => props.semantic,
      () => auth.state.userId,
      () => auth.state.isLoading,
      retry,
    ],
    async (_, __, cleanup) => {
      busy.value = true
      failed.value = false
      best.value = undefined
      counts.value = {}
      if (auth.state.isLoading) return
      const controller = new AbortController()
      cleanup(() => controller.abort())
      try {
        const { data } = await searchWaves(
          {
            search: props.term,
            category: 'dictionary',
            semantic: props.semantic,
          },
          controller.signal
        )
        if (controller.signal.aborted) return
        counts.value = data.source_counts ?? {}
        best.value = sources.find((s) => s.key === data.best_source)?.key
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
