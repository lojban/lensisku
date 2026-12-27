<template>
  <div class="flex flex-col h-full min-h-0 overflow-auto pt-3">
    <header class="shrink-0 px-3 mb-2">
      <RouterLink
        class="inline-flex items-center gap-1 min-h-11 text-sm text-nav-link hover:underline"
        :to="localePath('/bulk-import')"
        ><ArrowLeft class="h-4 w-4 shrink-0" />{{ t('bulkImport.title') }}</RouterLink
      >
      <h1 class="page-section-title">{{ t('bulkImportClients.title') }}</h1>
    </header>
    <section class="min-h-36 flex-1 overflow-y-auto px-3" :aria-busy="loadingClients">
      <p v-if="loadingClients" class="py-4 text-center">
        {{ t('bulkImportClients.loadingGroups') }}
      </p>
      <div
        v-else-if="clientsError"
        class="rounded-lg bg-red-50 text-red-800 text-center p-3"
        role="alert"
      >
        <p>{{ t('bulkImportClients.loadGroupsError') }}</p>
        <Button variant="neutral" type="button" class="mt-2 !min-h-11" @click="fetchClients">{{
          t('bulkImport.retry')
        }}</Button>
      </div>
      <p v-else-if="!clients.length" class="py-4 text-sm text-center text-gray-600">
        {{ t('bulkImportClients.noGroups') }}
      </p>
      <ul v-else class="space-y-3 pb-3">
        <li
          v-for="{ client, state } in groups"
          :key="client.client_id"
          class="rounded-xl border shadow-sm bg-white"
        >
          <button
            type="button"
            class="block w-full text-left p-3 rounded-xl hover:bg-blue-50"
            :aria-expanded="!!state"
            @click="toggle(client.client_id)"
          >
            <span class="flex items-center justify-between gap-2 text-sm text-gray-600">
              <span>{{ t('bulkImportClients.definitionsCount', { count: client.count }) }}</span>
              <span class="flex items-center text-nav-link gap-1">
                {{ t(!!state ? 'bulkImportClients.collapse' : 'bulkImportClients.expand') }}
                <ChevronDown class="shrink-0 w-4 h-4" :class="{ 'rotate-180': !!state }" />
              </span>
            </span>
            <span class="sr-only">{{ t('bulkImportClients.clientIdLabel') }}</span>
            <span class="block text-xs font-mono break-all mt-1 text-gray-800">{{
              client.client_id
            }}</span>
          </button>
          <div v-if="state" class="border-t px-3 py-2 text-sm">
            <p v-if="state.loading && !state.rows.length">
              {{ t('bulkImportClients.loadingDefinitions') }}
            </p>
            <p v-else-if="!state.rows.length && !state.error">
              {{ t('bulkImportClients.noDefinitions') }}
            </p>
            <ul v-if="state.rows.length" class="divide-y">
              <li
                v-for="def in state.rows"
                :key="def.definitionid"
                class="py-2 [overflow-wrap:anywhere]"
              >
                <span class="text-xs text-gray-500 mr-2">{{ def.langrealname }}</span>
                <strong>{{ def.valsiword }}</strong>
                <p class="text-gray-700">{{ truncateDefinition(def.definition) }}</p>
              </li>
            </ul>
            <div v-if="state.error" role="alert" class="rounded-lg bg-red-50 p-2 text-red-800">
              <p>
                {{
                  t(
                    state.rows.length
                      ? 'bulkImportClients.loadMoreError'
                      : 'bulkImportClients.loadDefinitionsError'
                  )
                }}
              </p>
              <Button
                type="button"
                variant="neutral"
                class="mt-2 !min-h-11"
                @click="fetchPage(client.client_id)"
                >{{ t('bulkImport.retry') }}</Button
              >
            </div>
            <Button
              v-else-if="state.more && state.rows.length"
              type="button"
              variant="insert"
              class="w-full !min-h-11"
              :disabled="state.loading"
              @click="fetchPage(client.client_id)"
            >
              {{
                t(state.loading ? 'bulkImportClients.loadingMore' : 'bulkImportClients.loadMore')
              }}
            </Button>
          </div>
        </li>
      </ul>
    </section>
    <PublicDomainNotice />
  </div>
</template>
<script setup lang="ts">
import { computed, ref, onMounted, reactive } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowLeft, ChevronDown } from '@lucide/vue'
import { Button } from '@packages/ui'
import { useSeoHead } from '@/composables/useSeoHead'
import { useLocalePath } from '@/composables/useLocalePath'
import PublicDomainNotice from '@/components/PublicDomainNotice.vue'
import { getBulkImportClients, getBulkImportClientDefinitions } from '@/api'
const { t } = useI18n()
const localePath = useLocalePath()
useSeoHead({ title: () => t('bulkImportClients.title'), robots: 'noindex, nofollow' })
type Definition = {
  definitionid: number
  definition: string
  valsiword: string
  langrealname: string
}
type PageState = {
  rows: Definition[]
  loading: boolean
  error: boolean
  page: number
  more: boolean
}
const clients = ref<{ client_id: string; count: number }[]>([])
const expanded = reactive(new Map<string, PageState>())
const groups = computed(() =>
  clients.value.map((client) => ({ client, state: expanded.get(client.client_id) }))
)
const loadingClients = ref(true)
const clientsError = ref(false)
const pageSize = 10

async function fetchClients() {
  loadingClients.value = true
  clientsError.value = false
  try {
    clients.value = (await getBulkImportClients()).data
  } catch {
    clientsError.value = true
  } finally {
    loadingClients.value = false
  }
}
function toggle(id: string) {
  if (expanded.delete(id)) return
  expanded.set(id, { rows: [], page: 0, more: true, loading: false, error: false })
  void fetchPage(id)
}
async function fetchPage(id: string) {
  const state = expanded.get(id)
  if (!state || state.loading || !state.more) return
  state.loading = true
  state.error = false
  const page = state.page + 1
  try {
    const { data } = await getBulkImportClientDefinitions(id, { page, per_page: pageSize })
    if (expanded.get(id) !== state) return
    const rows: Definition[] = data.definitions
    const known = new Set(state.rows.map((row) => row.definitionid))
    state.rows.push(...rows.filter((row) => !known.has(row.definitionid)))
    state.page = page
    state.more = rows.length === pageSize && page * pageSize < data.total
  } catch {
    state.error = true
  } finally {
    state.loading = false
  }
}
function truncateDefinition(text: string) {
  return text.length > 100 ? Array.from(text).slice(0, 100).join('') + '…' : text
}
onMounted(fetchClients)
</script>
