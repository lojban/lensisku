<template>
  <form class="card-base card-elevated h-auto gap-4 p-3 sm:p-6" @submit.prevent="handleExport">
    <header class="page-header-title-row">
      <div class="page-header-body sm:flex-1">
        <h1 class="page-section-title">{{ t('dictionaryExport.title') }}</h1>
        <p class="page-header-description">{{ t('dictionaryExport.description') }}</p>
      </div>
      <RouterLink
        :to="localePath('/export/cached')"
        class="inline-flex min-h-11 items-center gap-2 text-sm font-medium text-nav-link hover:underline focus-visible:ring-2 focus-visible:ring-nav-link"
      >
        <DownloadIcon class="h-4 w-4 shrink-0" aria-hidden="true" />
        {{ t('dictionaryExport.viewCached') }}
      </RouterLink>
    </header>

    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
      <div class="min-w-0 space-y-2">
        <label class="block text-sm font-medium text-gray-700" for="source-language-select">{{
          t('dictionaryExport.languageFrom')
        }}</label>
        <Select
          id="source-language-select"
          v-model="selectedSourceLanguage"
          searchable
          :search-placeholder="t('filters.searchLanguages')"
          :empty-filter-label="t('filters.noMatches')"
          select-class="input-field !h-11"
          :aria-label="t('dictionaryExport.languageFrom')"
          :options="[
            { value: '', label: t('dictionaryExport.sourceLangDefault') },
            ...languages.map((lang) => ({ value: lang.tag, label: lang.real_name })),
          ]"
        />
      </div>
      <div class="min-w-0 space-y-2">
        <label class="block text-sm font-medium text-gray-700" for="target-language-select">{{
          t('dictionaryExport.languageTo')
        }}</label>
        <Select
          id="target-language-select"
          v-model="selectedLanguage"
          searchable
          :search-placeholder="t('filters.searchLanguages')"
          :empty-filter-label="t('filters.noMatches')"
          select-class="input-field !h-11"
          :aria-label="t('dictionaryExport.languageTo')"
          :options="[
            { value: '', label: t('dictionaryExport.selectLanguage') },
            ...languages.map((lang) => ({ value: lang.tag, label: lang.real_name })),
          ]"
        />
      </div>
    </div>

    <ExportFormatPicker v-model="selectedFormat" />
    <footer
      class="flex flex-col gap-3 border-t border-gray-200 pt-3 md:flex-row md:items-center md:justify-between"
    >
      <Checkbox
        id="positiveScoresOnly"
        v-model="positiveScoresOnly"
        class="checkbox-toggle shrink-0"
      >
        <span class="text-sm text-gray-700">{{ t('dictionaryExport.positiveScoresOnly') }}</span>
      </Checkbox>
      <Button
        type="submit"
        variant="read"
        class="w-full !min-h-11 !text-sm !px-2 shrink-0 sm:w-auto sm:!px-6"
        :disabled="!canExport"
        :loading="isLoading"
        :aria-busy="isLoading"
      >
        <template #icon><ExportIcon class="h-4 w-4" aria-hidden="true" /></template>
        {{ t('dictionaryExport.exportButton') }}
      </Button>
      <span role="status" class="sr-only">{{
        isLoading ? t('dictionaryExport.generating') : ''
      }}</span>
    </footer>
    <div
      v-if="loadFailed"
      role="alert"
      class="flex flex-col items-center gap-2 p-3 text-center text-sm text-red-800"
    >
      {{ t('languageList.loadError')
      }}<Button type="button" class="!min-h-11" variant="neutral" @click="loadLanguages">{{
        t('dictionaryExport.retry')
      }}</Button>
    </div>
    <p v-if="failed" role="alert" class="text-sm mt-2 text-red-800">
      {{ t('searchExport.failed') }}
    </p>
  </form>
</template>

<script setup lang="ts">
import { Button, Checkbox, DownloadIcon, ExportIcon, Select } from '@packages/ui'
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { getLanguages, exportDictionary } from '@/api'

import ExportFormatPicker from '@/components/ExportFormatPicker.vue'
import { downloadExport } from '@/utils/exportDownload'
import { exportExtension, type ExportFormat } from '@/utils/exportFormat'
import { useLocalePath } from '@/composables/useLocalePath'
const localePath = useLocalePath()
import { useSeoHead } from '@/composables/useSeoHead'

const { t } = useI18n()

const failed = ref(false)
const languages = ref([])
const STORAGE_KEY = 'dictionaryExport_selectedLanguage'
const SOURCE_LANG_STORAGE_KEY = 'dictionaryExport_selectedSourceLanguage'

const getInitialLanguage = (languages) => {
  if (typeof window === 'undefined') return

  // Try localStorage first
  const storedLang = localStorage.getItem(STORAGE_KEY)
  if (storedLang && languages.some((lang) => lang.tag === storedLang)) {
    return storedLang
  }
}

const getInitialSourceLanguage = (languages) => {
  if (typeof window === 'undefined') return ''

  const stored = localStorage.getItem(SOURCE_LANG_STORAGE_KEY)
  // Allow empty string (= Lojban default)
  if (stored !== null && (stored === '' || languages.some((lang) => lang.tag === stored))) {
    return stored
  }
  return ''
}

const selectedLanguage = ref('')
const selectedSourceLanguage = ref('')
const selectedFormat = ref<ExportFormat>('pdf')
const positiveScoresOnly = ref(true)
const isLoading = ref(false)

const loadFailed = ref(false)

// Update page title based on selected language and format
useSeoHead({
  title: computed(() => {
    const languageName =
      languages.value.find((lang) => lang.tag === selectedLanguage.value)?.real_name ||
      t('dictionaryExport.title')
    const formatName = t(`dictionaryExport.formats.${selectedFormat.value}.label`)
    return `${languageName} ${formatName}`
  }),
})

// Computed properties
const canExport = computed(() => {
  return selectedLanguage.value && selectedFormat.value && !isLoading.value
})

// Load languages when component mounts
async function loadLanguages() {
  loadFailed.value = false
  try {
    const response = await getLanguages()
    languages.value = response.data
    const candidateLanguage = getInitialLanguage(languages.value)
    if (candidateLanguage) selectedLanguage.value = candidateLanguage
    selectedSourceLanguage.value = getInitialSourceLanguage(languages.value)
  } catch {
    loadFailed.value = true
  }
}
onMounted(loadLanguages)
// Watch selectedLanguage and save to localStorage
watch(selectedLanguage, (newLang) => {
  if (typeof window === 'undefined') return

  if (newLang) {
    localStorage.setItem(STORAGE_KEY, newLang)
  }
})

// Watch selectedSourceLanguage and save to localStorage
watch(selectedSourceLanguage, (newLang) => {
  if (typeof window === 'undefined') return
  localStorage.setItem(SOURCE_LANG_STORAGE_KEY, newLang)
})

const lifetime = new AbortController()
onUnmounted(() => lifetime.abort())

const handleExport = async () => {
  if (!canExport.value) return

  failed.value = false
  isLoading.value = true

  try {
    const target = selectedLanguage.value
    const sourceTag = selectedSourceLanguage.value || 'jbo'
    const format = selectedFormat.value
    const paramsObj: Record<string, string> = {
      format,
      background: 'true',
      positive_scores_only: positiveScoresOnly.value ? 'true' : 'false',
    }
    if (selectedSourceLanguage.value) {
      paramsObj.source_lang = selectedSourceLanguage.value
    }
    const params = new URLSearchParams(paramsObj).toString()
    const deadline = Date.now() + 15 * 60_000
    const request = () => exportDictionary(target, params, lifetime.signal)
    let response = await request()
    while (response.status === 202 && Date.now() < deadline) {
      const seconds = Number(response.headers['retry-after']) || 5
      await new Promise((resolve) => setTimeout(resolve, Math.min(30, Math.max(1, seconds)) * 1000))
      if (lifetime.signal.aborted) return
      response = await request()
    }
    if (response.status !== 200) {
      failed.value = true
      return
    }

    downloadExport(response, `dictionary-${sourceTag}-${target}.${exportExtension(format)}`)
  } catch {
    if (!lifetime.signal.aborted) failed.value = true
  } finally {
    isLoading.value = false
  }
}
</script>
