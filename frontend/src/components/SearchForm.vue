<template>
  <div class="search-form max-w-3xl mx-auto w-full">
    <div class="relative flex w-full min-w-0">
      <SearchInput
        ref="searchInput"
        class="flex-1"
        :model-value="query"
        :placeholder="getPlaceholder"
        :is-loading="isSearching"
        @update:model-value="handleQueryUpdate"
        @search="handleSearch"
        @clear="handleClear"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import SearchInput from '@/components/SearchInput.vue'
import { normalizeSearchQuery } from '@/utils/searchQueryUtils'

const { t } = useI18n()

const props = defineProps({
  initialQuery: { type: String, default: '' },
  initialMode: { type: String, default: 'semantic' },
})

const emit = defineEmits(['search'])

const searchInput = ref<InstanceType<typeof SearchInput> | null>(null)
const query = ref(normalizeSearchQuery(props.initialQuery))
// Existing discussion links still supply comments mode. CombinedFilters owns semantic search.
const modeValue = computed(() => (props.initialMode === 'comments' ? 'comments' : 'dictionary'))
const isSearching = ref(false)
let searchTimeout: number | null = null

const getPlaceholder = computed(() =>
  modeValue.value === 'comments'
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
  clearSearchTimeout()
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
  searchInput.value?.focus()
}

watch(
  () => props.initialQuery,
  (newValue) => {
    clearSearchTimeout()
    query.value = normalizeSearchQuery(newValue)
  }
)

watch(() => props.initialMode, clearSearchTimeout)

onBeforeUnmount(() => {
  clearSearchTimeout()
})

defineExpose({
  focusInput: () => searchInput.value?.focus(),
})
</script>
