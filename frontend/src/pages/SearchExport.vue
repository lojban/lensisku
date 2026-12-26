<template>
  <h1 class="page-section-title">{{ t('searchExport.title') }}</h1>

  <p class="text-gray-600 text-sm my-2">{{ t('searchExport.description') }}</p>

  <div class="p-2 sm:p-5 bg-white rounded-lg shadow-sm space-y-4">
    <SearchInput
      v-model="searchQuery"
      class="w-full max-w-3xl"
      :placeholder="t('searchForm.placeholder.dictionary')"
      @search="updateUrlWithFilters"
      @clear="onClearSearch"
    />

    <CombinedFilters
      v-model="filters"
      :languages="languages"
      class="w-full"
      @change="handleFilterChange"
      @reset="handleFiltersReset"
    />

    <p v-if="!canExport" class="text-sm text-gray-500">{{ t('searchExport.emptyFilterHint') }}</p>

    <ExportFormatPicker v-model="selectedFormat" />
    <div class="flex flex-col sm:items-end">
      <Button
        type="button"
        variant="read"
        :loading="isLoading"
        :aria-busy="isLoading"
        :disabled="!canExport || isLoading"
        class="w-full sm:w-auto !min-h-11 !px-2 !text-sm"
        @click="handleExport"
      >
        {{ t('searchExport.exportButton') }}
        <template #icon><ExportIcon class="h-4 w-4" aria-hidden="true" /> </template> </Button
      ><span role="status" class="sr-only">{{
        isLoading ? t('searchExport.generating') : ''
      }}</span>
    </div>
    <div v-if="loadFailed" role="alert" class="text-sm text-red-800 text-center">
      {{ t('languageList.loadError')
      }}<Button type="button" class="!min-h-11" variant="neutral" @click="loadLanguages">{{
        t('dictionaryExport.retry')
      }}</Button>
    </div>
    <p v-if="failed" role="alert" class="text-sm mt-2 text-red-800">
      {{ t('searchExport.failed') }}
    </p>
  </div>
</template>

<script setup lang="ts">
import { Button, ExportIcon } from '@packages/ui'
import ExportFormatPicker from '@/components/ExportFormatPicker.vue'
import { downloadExport } from '@/utils/exportDownload'
import { exportExtension, exportFormat } from '@/utils/exportFormat'
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'

import { exportSearchResults, getLanguages } from '@/api'
import CombinedFilters from '@/components/CombinedFilters.vue'
import SearchInput from '@/components/SearchInput.vue'

import { useLanguageSelection } from '@/composables/useLanguageSelection'
import { useSeoHead } from '@/composables/useSeoHead'
import {
  combinedFiltersFromQuery,
  combinedFiltersToQuery,
  compactQuery,
  hasActiveSearchFilters,
  queryStr,
  wordTypesToQueryParam,
  type CombinedFiltersUrlState,
} from '@/utils/routeQuery'
import { normalizeSearchQuery } from '@/utils/searchQueryUtils'

const { t } = useI18n()
const failed = ref(false)
const { getInitialLanguages } = useLanguageSelection()
const route = useRoute()
const router = useRouter()

const languages = ref([])
const urlFilters = combinedFiltersFromQuery(route.query)
const searchQuery = ref(normalizeSearchQuery(queryStr(route.query.q)) as string)
const filters = ref({
  ...urlFilters,
  isSemantic: queryStr(route.query.mode) !== 'dictionary',
})
const selectedFormat = ref(exportFormat(queryStr(route.query.format)))
const isLoading = ref(false)

useSeoHead({
  title: computed(() => t('searchExport.title')),
  pathWithoutLocale: '/export/search',
})

function hasItemFiltersExceptCollection(filterState: CombinedFiltersUrlState): boolean {
  return Boolean(
    filterState.selmaho?.trim() ||
    filterState.usernames?.length ||
    filterState.excludeUsernames?.length ||
    filterState.word_type?.length ||
    filterState.selectedLanguages?.length ||
    filterState.includePopularCollections ||
    (filterState.source_langid && filterState.source_langid !== 1)
  )
}

const isCollectionOnlyExport = computed(() => queryStr(route.query.collection_only) === '1')

const useCollectionImportJson = computed(
  () =>
    selectedFormat.value === 'json' &&
    isCollectionOnlyExport.value &&
    filters.value.selectedCollections.length === 1 &&
    !searchQuery.value.trim() &&
    !hasItemFiltersExceptCollection(filters.value)
)

const canExport = computed(() => {
  return Boolean(searchQuery.value.trim() || hasActiveSearchFilters(filters.value))
})

function updateUrlWithFilters() {
  router.push({
    query: compactQuery({
      q: searchQuery.value || undefined,
      mode: filters.value.isSemantic ? 'semantic' : 'dictionary',
      collection_only: isCollectionOnlyExport.value ? '1' : undefined,
      format: selectedFormat.value,
      ...combinedFiltersToQuery(filters.value),
    }),
  })
}

function handleFilterChange() {
  updateUrlWithFilters()
}

function handleFiltersReset() {
  filters.value = {
    ...combinedFiltersFromQuery({}),
    selectedLanguages: [],
    searchInPhrases: true,
    isSemantic: true,
  }
  searchQuery.value = ''
  updateUrlWithFilters()
}

function onClearSearch() {
  searchQuery.value = ''
  updateUrlWithFilters()
}

function buildExportParams(): Record<string, string | number | boolean> {
  const params: Record<string, string | number | boolean> = {
    format: selectedFormat.value,
  }

  if (useCollectionImportJson.value) {
    params.full_collection = true
    params.collection_only = true
    params.collection_ids = filters.value.selectedCollections[0]
    return params
  }

  const search = searchQuery.value.trim()
  if (search) params.search = search
  if (filters.value.selectedLanguages.length > 0) {
    params.languages = filters.value.selectedLanguages.join(',')
  }
  if (filters.value.selmaho) params.selmaho = filters.value.selmaho
  if (!filters.value.selmaho) {
    const wordTypes = wordTypesToQueryParam(filters.value.word_type)
    if (wordTypes) params.word_type = wordTypes
  }
  if (filters.value.usernames?.length) {
    params.username = filters.value.usernames.join(',')
  }
  if (filters.value.excludeUsernames?.length) {
    params.exclude_usernames = filters.value.excludeUsernames.join(',')
  }
  if (filters.value.source_langid && filters.value.source_langid !== 1) {
    params.source_langid = filters.value.source_langid
  }
  if (filters.value.searchInPhrases !== undefined && filters.value.searchInPhrases !== null) {
    params.search_in_phrases = filters.value.searchInPhrases
  }
  if (filters.value.selectedCollections?.length) {
    params.collection_ids = filters.value.selectedCollections.join(',')
  }
  if (filters.value.includePopularCollections) {
    params.include_popular_collections = true
  }
  if (isCollectionOnlyExport.value) {
    params.collection_only = true
  }
  if (filters.value.isSemantic && search) {
    params.semantic = true
  }
  return params
}

const handleExport = async () => {
  if (!canExport.value || isLoading.value) return
  const format = selectedFormat.value

  failed.value = false
  isLoading.value = true
  updateUrlWithFilters()

  try {
    const response = await exportSearchResults(buildExportParams())
    if (response.status !== 200) {
      failed.value = true
      return
    }

    downloadExport(response, `search-export.${exportExtension(format)}`)
  } catch {
    failed.value = true
  } finally {
    isLoading.value = false
  }
}

watch(
  () => route.query,
  (query) => {
    if (query.q !== undefined) {
      searchQuery.value = normalizeSearchQuery(queryStr(query.q)) as string
    }
    const fromQuery = combinedFiltersFromQuery(query)
    if (query.langs !== undefined) {
      filters.value.selectedLanguages = fromQuery.selectedLanguages
    }
    filters.value.selectedCollections = fromQuery.selectedCollections
    filters.value.selmaho = fromQuery.selmaho
    filters.value.usernames = fromQuery.usernames
    filters.value.excludeUsernames = fromQuery.excludeUsernames
    filters.value.word_type = fromQuery.word_type
    filters.value.source_langid = fromQuery.source_langid
    filters.value.searchInPhrases = fromQuery.searchInPhrases
    filters.value.includePopularCollections = fromQuery.includePopularCollections
    filters.value.isExpanded = fromQuery.isExpanded
    const mode = queryStr(query.mode)
    if (mode === 'semantic' || mode === 'dictionary') {
      filters.value.isSemantic = mode === 'semantic'
    }
    selectedFormat.value = exportFormat(queryStr(query.format))
  }
)

const loadFailed = ref(false)
async function loadLanguages() {
  loadFailed.value = false
  try {
    const response = await getLanguages()
    languages.value = response.data
    if (!queryStr(route.query.langs) && !isCollectionOnlyExport.value) {
      filters.value.selectedLanguages = getInitialLanguages(route, languages.value)
    }
  } catch {
    loadFailed.value = true
  }
}
onMounted(loadLanguages)
</script>
