<template>
  <div class="flex flex-col h-full min-h-0">
    <div class="min-h-0 flex-1 overflow-y-auto p-3">
      <div
        class="flex flex-col items-start gap-1 sm:flex-row sm:justify-between sm:items-center mb-3"
      >
        <h1 class="page-section-title">{{ t('bulkImport.title') }}</h1>
        <RouterLink
          :to="localePath('/bulk-import/clients')"
          class="inline-flex min-h-11 items-center gap-2 text-sm text-nav-link hover:underline"
        >
          <History class="w-4 h-4 shrink-0" />{{ t('bulkImport.viewPastImportsLink') }}</RouterLink
        >
      </div>
      <div class="bg-white shadow-sm border rounded-xl p-3 sm:p-5">
        <div
          ref="dropZoneRef"
          class="rounded-lg border-2 border-dashed p-3 mb-3"
          :class="isOverDropZone ? 'border-blue-400 bg-blue-50' : 'border-gray-300'"
        >
          <div class="flex items-center justify-between gap-2 min-w-0">
            <label
              for="file-upload"
              class="inline-flex flex-1 min-w-0 min-h-11 cursor-pointer items-center gap-2 text-sm font-medium text-nav-link focus-within:ring-2 rounded-md"
              :class="{ 'opacity-50': isLoading }"
            >
              <ImportIcon class="h-5 w-5 shrink-0" /><span
                class="truncate"
                :title="csvFile?.name"
                >{{ csvFile?.name || t('bulkImport.uploadCsvLabel') }}</span
              >
              <FileInput
                id="file-upload"
                name="file-upload"
                class="sr-only"
                accept=".csv,text/csv"
                :disabled="isLoading"
                @change="handleFileUpload"
              />
            </label>
            <span v-if="!csvFile" class="hidden sm:inline text-gray-500 text-sm">{{
              t('bulkImport.dragAndDrop')
            }}</span>
            <Button
              v-else
              variant="neutral"
              type="button"
              class="!min-h-11 !min-w-11"
              :disabled="isLoading"
              :aria-label="t('bulkImport.removeFile')"
              @click="clearFile"
              ><X class="h-4 w-4"
            /></Button>
          </div>
          <details class="text-sm text-gray-600">
            <summary class="cursor-pointer py-2 [overflow-wrap:anywhere]">
              {{ t('bulkImport.formatHelp') }}
            </summary>
            <p class="[overflow-wrap:anywhere]">{{ t('bulkImport.csvFormat.title') }}</p>
            <p>{{ t('bulkImport.csvHeader') }}</p>
            <p
              v-for="line in [
                t('bulkImport.csvFormat.lineDesc'),
                t('bulkImport.csvFormat.glossDesc'),
                t('bulkImport.csvFormat.meaningDesc'),
                t('bulkImport.csvFormat.example'),
              ]"
              :key="line"
              class="mt-1 [overflow-wrap:anywhere]"
            >
              {{ line }}
            </p>
            <pre
              class="mt-1 overflow-x-auto bg-gray-50 p-2 text-xs"
            ><code>word,definition,notes,glosswords
{{ t('bulkImport.sample') }}</code></pre>
          </details>
        </div>
        <div class="mb-3">
          <label for="language" class="block text-sm font-medium text-gray-700 mb-2">
            {{ t('bulkImport.targetLanguageLabel') }}
          </label>
          <Select
            id="language"
            v-model="selectedLanguage"
            searchable
            :search-placeholder="t('filters.searchLanguages')"
            :empty-filter-label="t('filters.noMatches')"
            select-class="input-field w-full !h-11"
            :disabled="isLoading"
            :options="[
              { value: '', label: t('bulkImport.selectLanguagePlaceholder') },
              ...languages.map((lang) => ({ value: lang.id, label: lang.real_name })),
            ]"
          />
        </div>

        <div class="flex flex-col sm:flex-row justify-end gap-2 mt-3 sm:mt-0">
          <Button
            variant="create"
            type="button"
            class="w-full !min-h-11 !px-2 sm:w-auto order-1"
            :disabled="!canSubmit || isLoading || isCancelling"
            @click="submitImport"
          >
            <span v-if="isLoading"> {{ t('bulkImport.processing') }} </span>
            <span v-else> {{ t('bulkImport.importButton') }} </span>
            <template v-if="!isLoading" #icon>
              <ImportIcon class="h-5 w-5" aria-hidden="true" />
            </template>
          </Button>
          <Button
            v-if="importProcessId"
            variant="neutral"
            type="button"
            class="w-full !min-h-11 !px-2 sm:w-auto order-2"
            :disabled="isCancelling"
            @click="cancelJob"
          >
            <span v-if="isCancelling"> {{ t('bulkImport.cancelling') }} </span>
            <span v-else> {{ t('bulkImport.cancelButton') }} </span>
          </Button>
        </div>

        <details
          v-if="!storedClientId && !isLoading && !importProcessId"
          class="mt-4 border-t pt-2"
        >
          <summary class="cursor-pointer py-3 text-sm text-gray-700">
            {{ t('bulkImport.deleteByIdTitle') }}
          </summary>
          <div class="flex flex-col gap-2 sm:flex-row">
            <Input
              v-model="inputClientId"
              :aria-label="t('bulkImport.clientIdLabel')"
              :placeholder="t('bulkImport.pasteClientIdPlaceholder')"
              :disabled="isDeleting"
              class="!min-h-11 flex-1 font-mono text-sm"
            />
            <Button
              variant="delete"
              type="button"
              class="!min-h-11"
              :disabled="!inputClientId.trim() || isDeleting"
              @click="deleteByClientId"
              >{{ isDeleting ? t('bulkImport.deleting') : t('bulkImport.deleteButton') }}</Button
            >
          </div>
        </details>
        <div v-if="languageFailed" role="alert" class="text-red-700 text-sm mt-2">
          {{ t('bulkImport.status.loadLanguagesError') }}
          <Button variant="neutral" class="!min-h-11" @click="loadLanguages">{{
            t('bulkImport.retry')
          }}</Button>
        </div>
        <p
          v-if="statusMessage"
          :role="statusType === 'error' ? 'alert' : 'status'"
          class="mt-3 rounded-lg p-3 text-sm [overflow-wrap:anywhere]"
          :class="
            statusType === 'success'
              ? 'bg-green-50 text-green-800'
              : statusType === 'error'
                ? 'bg-red-50 text-red-800'
                : 'bg-blue-50 text-blue-800'
          "
        >
          {{ statusMessage }}
        </p>
        <div
          v-if="logs.length"
          class="mt-2 max-h-44 overflow-y-auto rounded-lg bg-gray-50 px-3 text-sm"
        >
          <div
            v-for="log in logs"
            :key="log.current"
            class="py-2 [overflow-wrap:anywhere]"
            :class="log.success ? 'text-green-800' : 'text-red-800'"
          >
            <span
              >{{ log.current }}.
              {{
                log.success
                  ? t('bulkImport.status.importedSuccess')
                  : t('bulkImport.status.importError')
              }}
            </span>
            <strong v-if="log.word">{{ log.word }}</strong>
          </div>
        </div>
        <div v-if="storedClientId" class="mt-3 rounded-lg bg-blue-50 p-3 text-sm text-blue-800">
          {{ t('bulkImport.clientIdLabel') }}
          <div class="flex items-center gap-2">
            <strong class="break-all min-w-0 font-mono text-xs">{{ storedClientId }}</strong>
            <ClipboardButton
              class="!min-h-11 !min-w-11 shrink-0"
              :content="storedClientId"
              :title="t('bulkImport.copyClientIdTitle')"
            />
          </div>
          <p class="text-xs">{{ t('bulkImport.saveIdNote') }}</p>
          <Button
            v-if="!isLoading && !importProcessId"
            variant="delete"
            type="button"
            class="mt-3 w-full !min-h-11 !px-2 sm:w-auto"
            :disabled="isDeleting"
            @click="deleteByClientId"
            >{{
              isDeleting ? t('bulkImport.deleting') : t('bulkImport.deleteDefinitionsButton')
            }}</Button
          >
        </div>
      </div>
    </div>
    <PublicDomainNotice />
  </div>
</template>
<script setup lang="ts">
import PublicDomainNotice from '@/components/PublicDomainNotice.vue'
import { Button, FileInput, ImportIcon, Input, Select } from '@packages/ui'
import { useDropZone } from '@vueuse/core'
import { ref, computed, onMounted, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'

import {
  cancelBulkImport,
  deleteBulkDefinitions,
  getApiBaseUrl,
  getAuthHeaders,
  getLanguages,
} from '../api'
import ClipboardButton from '@/components/ClipboardButton.vue'
import { useSeoHead } from '@/composables/useSeoHead'
import { History, X } from '@lucide/vue'
import { useLocalePath } from '@/composables/useLocalePath'
import { importByteLimit, importEvents } from '@/utils/importStream'

const { t } = useI18n()
const localePath = useLocalePath()
useSeoHead({ title: () => t('bulkImport.title'), robots: 'noindex, nofollow' })

const languages = ref<{ id: number; real_name: string }[]>([])
const selectedLanguage = ref<number | string>('')
const languageFailed = ref(false)
const csvFile = ref<File | null>(null)
const isLoading = ref(false)
const isDeleting = ref(false)
const isCancelling = ref(false)
const importProcessId = ref('')
const storedClientId = ref('')
const inputClientId = ref('')
const statusMessage = ref('')
const statusType = ref<'error' | 'success' | 'info'>('info')
const logs = ref<{ current: number; word?: string; success: boolean }[]>([])
const dropZoneRef = ref<HTMLElement>()
const lifetime = new AbortController()
const { isOverDropZone } = useDropZone(dropZoneRef, (files) => selectFile(files))
const canSubmit = computed(
  () =>
    !!csvFile.value &&
    languages.value.some((lang) => lang.id === Number(selectedLanguage.value)) &&
    !isLoading.value &&
    !isDeleting.value &&
    !isCancelling.value
)

function setStatus(message: string, type: 'error' | 'success' | 'info' = 'info') {
  statusMessage.value = message
  statusType.value = type
}

async function loadLanguages() {
  languageFailed.value = false
  try {
    languages.value = (await getLanguages()).data
  } catch {
    languageFailed.value = true
  }
}

function clearFile() {
  csvFile.value = null
  const input = document.getElementById('file-upload') as HTMLInputElement | null
  if (input) input.value = ''
}

function selectFile(files: File[] | FileList | null) {
  if (isLoading.value || !files?.length) return
  const file = files[0]
  if (
    !file ||
    files.length !== 1 ||
    !file.name.toLowerCase().endsWith('.csv') ||
    !file.size ||
    file.size > importByteLimit
  ) {
    clearFile()
    setStatus(t('bulkImport.fileError'), 'error')
    return
  }
  csvFile.value = file
  setStatus('')
}

function handleFileUpload(event: Event) {
  if (event.target instanceof HTMLInputElement) selectFile(event.target.files)
}

function remember(key: 'lastImportClientId' | 'lastImportProcessId', id: string) {
  if (key === 'lastImportClientId') storedClientId.value = id
  else importProcessId.value = id
  try {
    if (id) localStorage.setItem(key, id)
    else localStorage.removeItem(key)
  } catch {
    // Browser storage is optional. Keep the ID available in the current page.
  }
}

async function submitImport() {
  const file = csvFile.value
  if (!file || !canSubmit.value) return
  const lang_id = Number(selectedLanguage.value)
  isLoading.value = true
  logs.value = []
  setStatus('')
  let currentId = ''
  try {
    let csv: string
    try {
      csv = new TextDecoder('utf-8', { fatal: true }).decode(await file.arrayBuffer())
    } catch {
      setStatus(t('bulkImport.fileError'), 'error')
      return
    }
    if (lifetime.signal.aborted) return
    const body = JSON.stringify({ lang_id, csv })
    if (!csv.trim() || new Blob([body]).size > importByteLimit) {
      setStatus(t('bulkImport.fileError'), 'error')
      return
    }
    const response = await fetch(getApiBaseUrl() + '/jbovlaste/bulk-import', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', ...getAuthHeaders() },
      body,
      signal: lifetime.signal,
    })
    if (!response.ok || !response.body) {
      setStatus(
        t(response.status === 413 ? 'bulkImport.fileError' : 'bulkImport.status.importFailed'),
        'error'
      )
      return
    }
    for await (const event of importEvents(response.body)) {
      if (lifetime.signal.aborted) return
      switch (event.type) {
        case 'client_id':
          currentId = event.client_id
          remember('lastImportProcessId', currentId)
          remember('lastImportClientId', currentId)
          setStatus(t('bulkImport.status.importStarted'))
          break
        case 'start':
          setStatus(t('bulkImport.processed') + ' 0 / ' + event.total)
          break
        case 'progress':
          logs.value.unshift({ current: event.current, word: event.word, success: event.success })
          if (logs.value.length > 200) logs.value.pop()
          setStatus(
            t('bulkImport.processed') +
              ' ' +
              event.current +
              ' · ' +
              event.success_count +
              ' ✓ · ' +
              event.error_count +
              ' ✗'
          )
          break
        case 'complete':
          if (currentId && event.client_id !== currentId) {
            setStatus(t('bulkImport.status.unexpectedEnd'), 'error')
            return
          }
          remember('lastImportClientId', event.client_id)
          if (importProcessId.value === currentId) remember('lastImportProcessId', '')
          setStatus(
            t('bulkImport.status.importFinished', {
              success_count: event.success_count,
              error_count: event.error_count,
            }),
            event.success ? 'success' : 'error'
          )
          if (event.success) clearFile()
          return
        case 'error':
          if (importProcessId.value === currentId) remember('lastImportProcessId', '')
          if (event.error === 'cancelled') setStatus(t('bulkImport.cancelled'))
          else setStatus(t('bulkImport.status.importFailed'), 'error')
          return
      }
    }
    setStatus(t('bulkImport.status.unexpectedEnd'), 'error')
  } catch {
    if (!lifetime.signal.aborted)
      setStatus(
        t(currentId ? 'bulkImport.status.unexpectedEnd' : 'bulkImport.status.importFailed'),
        'error'
      )
  } finally {
    isLoading.value = false
  }
}

async function cancelJob() {
  const id = importProcessId.value
  if (!id || isCancelling.value) return
  isCancelling.value = true
  try {
    const response = await cancelBulkImport(id)
    if (importProcessId.value !== id || lifetime.signal.aborted) return
    if (response.data?.success !== true) {
      setStatus(t('bulkImport.status.cancelFailed'), 'error')
      return
    }
    remember('lastImportProcessId', '')
    setStatus(t('bulkImport.status.cancellationRequested'))
  } catch {
    if (importProcessId.value === id) setStatus(t('bulkImport.status.cancelFailed'), 'error')
  } finally {
    isCancelling.value = false
  }
}

async function deleteByClientId() {
  const id = storedClientId.value || inputClientId.value.trim()
  if (!id || isDeleting.value || isLoading.value || isCancelling.value || importProcessId.value)
    return
  if (!window.confirm(t('bulkImport.confirmDelete', { id }))) return
  isDeleting.value = true
  try {
    const { data } = await deleteBulkDefinitions(id)
    if (lifetime.signal.aborted) return
    if (!Array.isArray(data?.deleted) || !Array.isArray(data?.skipped)) {
      setStatus(t('bulkImport.deleteFailed'), 'error')
      return
    }
    setStatus(
      t('bulkImport.status.deletedDefinitions', {
        deleted: data.deleted.length,
        skipped: data.skipped.length,
      }),
      'success'
    )
    if (storedClientId.value === id && !data.skipped.length) remember('lastImportClientId', '')
    if (!data.skipped.length) inputClientId.value = ''
    logs.value = []
  } catch {
    setStatus(t('bulkImport.deleteFailed'), 'error')
  } finally {
    isDeleting.value = false
  }
}

onMounted(() => {
  void loadLanguages()
  try {
    storedClientId.value = localStorage.getItem('lastImportClientId') || ''
    importProcessId.value = localStorage.getItem('lastImportProcessId') || ''
  } catch {
    return
  }
  if (importProcessId.value) setStatus(t('bulkImport.status.foundExistingProcess'))
})
onBeforeUnmount(() => lifetime.abort())
</script>
