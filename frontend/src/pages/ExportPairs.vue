<template>
  <h1 class="page-section-title">{{ t('exportPairs.title') }}</h1>

  <div class="bg-white rounded-lg shadow p-3 sm:p-6">
    <p class="text-gray-600 text-sm mb-4">{{ t('exportPairs.description') }}</p>

    <form class="space-y-4" @submit.prevent="handleExport">
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <!-- From Language -->
        <div>
          <label for="fromLang" class="block text-sm font-medium text-gray-700 mb-2">
            {{ t('exportPairs.fromLanguage') }}
          </label>
          <Select
            id="fromLang"
            v-model="fromLang"
            searchable
            :search-placeholder="t('filters.searchLanguages')"
            :empty-filter-label="t('filters.noMatches')"
            select-class="input-field w-full !h-11"
            required
            :options="[
              { value: '', label: t('exportPairs.selectLanguage'), disabled: true },
              ...languages.map((lang) => ({ value: lang.id, label: lang.real_name })),
            ]"
          />
        </div>
        <!-- To Language -->
        <div>
          <label for="toLang" class="block text-sm font-medium text-gray-700 mb-2">
            {{ t('exportPairs.toLanguage') }}
          </label>
          <Select
            id="toLang"
            v-model="toLang"
            searchable
            :search-placeholder="t('filters.searchLanguages')"
            :empty-filter-label="t('filters.noMatches')"
            select-class="input-field w-full !h-11"
            required
            :options="[
              { value: '', label: t('exportPairs.selectLanguage'), disabled: true },
              ...languages.map((lang) => ({ value: lang.id, label: lang.real_name })),
            ]"
          />
        </div>
      </div>

      <div class="pt-1">
        <Button
          variant="create"
          type="submit"
          class="w-full !min-h-11 !text-sm sm:w-auto flex items-center justify-center gap-2"
          :disabled="isExporting || !isValid"
        >
          <ExportIcon v-if="!isExporting" class="h-5 w-5" />
          <Loader2 v-else class="h-5 w-5 animate-spin" />
          <span>{{
            isExporting ? t('exportPairs.exporting') : t('exportPairs.exportButton')
          }}</span>
        </Button>
      </div>
    </form>
    <div
      v-if="loadFailed"
      role="alert"
      class="flex flex-col items-center gap-2 p-3 text-center text-sm text-red-800"
    >
      {{ t('exportPairs.loadError')
      }}<Button type="button" class="!min-h-11" variant="neutral" @click="loadLanguages">{{
        t('dictionaryExport.retry')
      }}</Button>
    </div>
    <p v-if="failed" role="alert" class="text-sm mt-2 text-red-800">
      {{ t('exportPairs.exportError') }}
    </p>
  </div>
</template>

<script setup lang="ts">
import { Button, Select } from '@packages/ui'
import { ref, onMounted, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { ExportIcon } from '@packages/ui'
import { Loader2 } from '@lucide/vue'
import { getLanguages, exportLinkedPairs } from '@/api'
import { useSeoHead } from '@/composables/useSeoHead'
import { downloadExport } from '@/utils/exportDownload'

const { t } = useI18n()
const failed = ref(false)

useSeoHead({
  title: t('exportPairs.pageTitle'),
  description: t('exportPairs.pageDescription'),
})

const languages = ref<{ id: number; real_name: string }[]>([])
const fromLang = ref<number | string>(1)
const toLang = ref<number | string>(2)
const loadFailed = ref(false)
const isExporting = ref(false)
const isValid = computed(
  () =>
    Number(fromLang.value) !== Number(toLang.value) &&
    [fromLang.value, toLang.value].every((id) =>
      languages.value.some((lang) => lang.id === Number(id))
    )
)
async function loadLanguages() {
  loadFailed.value = false
  try {
    languages.value = (await getLanguages()).data
    if (!languages.value.some((l) => l.id === 1)) fromLang.value = ''
    if (!languages.value.some((l) => l.id === 2)) toLang.value = ''
  } catch {
    loadFailed.value = true
  }
}
onMounted(loadLanguages)
const handleExport = async () => {
  if (!isValid.value || isExporting.value) return
  failed.value = false
  const from = fromLang.value,
    to = toLang.value

  isExporting.value = true
  try {
    const response = await exportLinkedPairs(from, to)
    if (response.status === 200) downloadExport(response, `pairs_${from}_${to}.tsv`)
    else failed.value = true
  } catch {
    failed.value = true
  } finally {
    isExporting.value = false
  }
}
</script>
