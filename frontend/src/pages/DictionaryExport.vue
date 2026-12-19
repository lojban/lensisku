<template>
  <form class="card-base card-elevated h-auto gap-6 p-4 sm:p-6" @submit.prevent="handleExport">
    <header class="page-header-title-row">
      <div class="page-header-body sm:flex-1">
        <h1 class="page-section-title">{{ t('dictionaryExport.title') }}</h1>
        <p class="page-header-description">{{ t('dictionaryExport.description') }}</p>
      </div>
      <RouterLink
        to="/export/cached"
        class="inline-flex items-center gap-2 text-sm font-medium text-nav-link hover:underline focus-visible:ring-2 focus-visible:ring-nav-link"
      >
        <DownloadIcon class="h-4 w-4 shrink-0" aria-hidden="true" />
        {{ t('dictionaryExport.viewCached') }}
      </RouterLink>
    </header>

    <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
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
          select-class="input-field !h-10"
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
          select-class="input-field !h-10"
          :aria-label="t('dictionaryExport.languageTo')"
          :options="[
            { value: '', label: t('dictionaryExport.selectLanguage') },
            ...languages.map((lang) => ({ value: lang.tag, label: lang.real_name })),
          ]"
        />
      </div>
    </div>

    <fieldset class="min-w-0">
      <legend class="mb-2 text-sm font-medium text-gray-700">
        {{ t('dictionaryExport.formatLabel') }}
      </legend>
      <div class="grid gap-2 sm:grid-cols-3 min-[864px]:grid-cols-5">
        <label
          v-for="format in exportFormats"
          :key="format"
          class="flex min-w-0 cursor-pointer flex-col gap-1 rounded-xl border p-3 text-sm transition-colors focus-within:ring-2 focus-within:ring-nav-link focus-within:ring-offset-2"
          :class="
            selectedFormat === format
              ? 'border-nav-link bg-nav-link/5'
              : 'border-gray-200 hover:border-nav-link'
          "
        >
          <span class="flex items-center gap-2 font-semibold text-gray-800">
            <input
              v-model="selectedFormat"
              type="radio"
              name="format"
              :value="format"
              class="h-4 w-4 shrink-0 accent-nav-link"
            />
            {{ t(`dictionaryExport.formats.${format}.label`) }}
          </span>
          <span class="text-gray-600 [overflow-wrap:anywhere]">{{
            t(`dictionaryExport.formats.${format}.description`)
          }}</span>
        </label>
      </div>
    </fieldset>

    <footer
      class="flex flex-col gap-4 border-t border-gray-200 pt-5 sm:flex-row sm:items-center sm:justify-between"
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
        size="lg"
        class="w-full shrink-0 sm:w-auto sm:!px-6"
        :disabled="!canExport"
        :loading="isLoading"
        :aria-busy="isLoading"
      >
        <template #icon><ExportIcon class="h-5 w-5" aria-hidden="true" /></template>
        {{ t('dictionaryExport.exportButton') }}
      </Button>
      <span role="status" class="sr-only">{{
        isLoading ? t('dictionaryExport.generating') : ''
      }}</span>
    </footer>
  </form>
</template>

<script setup lang="ts">
import { Button, Checkbox, DownloadIcon, ExportIcon, Select } from '@packages/ui'
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { getLanguages, exportDictionary } from '@/api'
import { useError } from '@/composables/useError'
import { useSeoHead } from '@/composables/useSeoHead'

const { t } = useI18n()

const { showError, clearError } = useError()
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
const selectedFormat = ref('pdf')
const positiveScoresOnly = ref(true)
const isLoading = ref(false)

const exportFormats = ['pdf', 'latex', 'xml', 'json', 'tsv']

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
onMounted(async () => {
  try {
    const response = await getLanguages()
    languages.value = response.data
    const candidateLanguage = getInitialLanguage(languages.value)
    if (candidateLanguage) selectedLanguage.value = candidateLanguage
    selectedSourceLanguage.value = getInitialSourceLanguage(languages.value)
  } catch {
    showError(t('languageList.loadError'))
  }
})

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

  clearError()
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
      showError(t('searchExport.failed'))
      return
    }

    // Get filename from Content-Disposition header or generate default
    const contentDisposition = response.headers?.['content-disposition']
    const filename = contentDisposition
      ? contentDisposition.split('filename=')[1].replace(/"/g, '')
      : `dictionary-${sourceTag}-${target}.${format}`

    // Create download from blob
    const url = window.URL.createObjectURL(response.data)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    document.body.appendChild(a)
    a.click()
    window.URL.revokeObjectURL(url)
    a.remove()
  } catch (err) {
    if (lifetime.signal.aborted) return
    const message = err.response?.data instanceof Blob ? await err.response.data.text() : ''
    showError(message || t('searchExport.failed'))
  } finally {
    isLoading.value = false
  }
}
</script>
