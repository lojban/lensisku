<template>
  <div ref="form" class="search-form max-w-3xl mx-auto w-full">
    <SearchInput
      ref="searchInput"
      :model-value="query"
      :show-search-icon="allSources && buttonTheme === 'aqua'"
      :always-show-clear="allSources && focused"
      :aria-label="getPlaceholder"
      :placeholder="allSources && narrow ? t('activityFeed.search') : getPlaceholder"
      :maxlength="activity ? 256 : undefined"
      :is-loading="isSearching"
      @update:model-value="handleQueryUpdate"
      @search="handleSearch"
      @clear="handleClear"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch, onBeforeUnmount } from 'vue'
import { useFocusWithin, useMediaQuery } from '@vueuse/core'
import { useI18n } from 'vue-i18n'
import SearchInput from '@/components/SearchInput.vue'
import { useButtonTheme } from '@/composables/useButtonTheme'
import { useTopbarDraft } from '@/composables/useTopbarSearch'
import { normalizeSearchQuery } from '@/utils/searchQueryUtils'

const { t } = useI18n()
const { buttonTheme } = useButtonTheme()

const props = defineProps({
  allSources: Boolean,
  activity: Boolean,
  submitOnly: Boolean,
  initialQuery: { type: String, default: '' },
  initialMode: { type: String, default: 'semantic' },
})

const emit = defineEmits(['search'])

const draft = props.allSources ? useTopbarDraft() : undefined
const form = ref<HTMLElement | null>(null)
const { focused } = useFocusWithin(form)
const narrow = useMediaQuery('(max-width: 519px)')
const searchInput = ref<InstanceType<typeof SearchInput> | null>(null)
const query = ref(normalizeSearchQuery(props.initialQuery))
// Existing discussion links still supply comments mode. CombinedFilters owns semantic search.
const modeValue = computed(() => (props.initialMode === 'comments' ? 'comments' : 'dictionary'))
const isSearching = ref(false)
let searchTimeout: number | null = null

const getPlaceholder = computed(() =>
  props.allSources
    ? t('quickSearch.title')
    : modeValue.value === 'comments'
      ? t('searchForm.placeholder.comments')
      : t('searchForm.placeholder.dictionary')
)

function clearSearchTimeout() {
  if (searchTimeout !== null) {
    window.clearTimeout(searchTimeout)
    searchTimeout = null
  }
  isSearching.value = false
}

function emitSearch() {
  emit('search', { query: normalizeSearchQuery(query.value), mode: modeValue.value })
  isSearching.value = false
}

function handleQueryUpdate(value: string) {
  query.value = value
  if (draft) draft.value = value
  clearSearchTimeout()
  if (props.submitOnly) return
  if (!value.trim()) {
    emitSearch()
    return
  }
  searchTimeout = window.setTimeout(() => {
    emitSearch()
    searchTimeout = null
  }, 450)
}

function handleSearch() {
  clearSearchTimeout()
  emitSearch()
}

function handleClear() {
  if (props.allSources) {
    searchInput.value?.blur()
    return
  }
  searchInput.value?.focus()
}

watch(
  () => props.initialQuery,
  (newValue) => {
    clearSearchTimeout()
    if (draft) draft.value = undefined
    query.value = normalizeSearchQuery(newValue)
  }
)

watch(() => props.initialMode, clearSearchTimeout)

onBeforeUnmount(() => {
  if (draft) draft.value = undefined
  clearSearchTimeout()
})

defineExpose({
  focusInput: () => searchInput.value?.focus(),
})
</script>
