<template>
  <div class="filters space-y-4">
    <!-- Language row: top by default; on semantic graph page (`languagesInExpandedPanel`) it lives inside the expanded panel. -->

    <div class="filters-bar-row" :class="{ 'sm:!justify-end': languagesInExpandedPanel }">
      <div
        v-if="!languagesInExpandedPanel"
        class="filters-primary-selects"
        :class="{ '!grid-cols-1 sm:!w-80 sm:!flex-none': !showCollectionFilter }"
      >
        <MultiSelectDropdown
          v-model="selectedLangs"
          :options="languages"
          :suggested-options="languageSuggestions"
          :suggested-label="t('filters.recentSuggestions')"
          :max-selected-labels="3"
          :option-value="(lang: LanguageOption) => lang.id"
          :option-label="(lang: LanguageOption) => lang.real_name"
          :search-field-keys="languageFilterSearchFieldKeys"
          :placeholder="t('filters.selectLanguages')"
          :search-placeholder="t('filters.searchLanguages')"
          :select-all-label="t('filters.selectAll')"
          :deselect-all-label="t('filters.deselectAll')"
          :empty-filter-label="t('filters.noMatches')"
          :preface="t('filters.languagesPreface')"
          full-bleed-mobile-panel
          class="w-full min-w-0"
        />
        <MultiSelectDropdown
          v-if="showCollectionFilter"
          v-model="selectedCollectionUsers"
          :options="collectionUserOptions"
          :suggested-options="collectionUserSuggestions"
          :suggested-label="t('filters.recentSuggestions')"
          :max-selected-labels="3"
          :option-value="collectionUserOptionValue"
          :option-label="collectionUserOptionLabel"
          :search-field-keys="collectionUserSearchFieldKeys"
          :placeholder="t('filters.selectCollectionsAndUsers')"
          :search-placeholder="t('filters.searchCollectionsAndUsers')"
          :show-select-all="false"
          :option-section="collectionUserSection"
          :section-label="collectionUserSectionLabel"
          :empty-filter-label="t('filters.noCollectionUserMatches')"
          :preface="t('filters.collectionsAndUsersPreface')"
          full-bleed-mobile-panel
          class="w-full min-w-0"
          @open="onCollectionUserDropdownOpen"
          @search="onCollectionUserDropdownSearch"
        >
          <template #after-select-all>
            <div class="border-b border-gray-100">
              <label
                class="mx-1 flex cursor-pointer items-center gap-2 rounded-md px-2 py-2 text-sm text-gray-700 hover:bg-gray-50"
              >
                <input
                  type="checkbox"
                  class="checkmark-aqua shrink-0"
                  :checked="includePopularCollections"
                  @change="togglePopularCollections"
                />
                <span class="min-w-0 flex-1 truncate">{{
                  t('filters.includePopularCollections')
                }}</span>
              </label>
            </div>
          </template>
          <template #option="{ option }">
            <span v-if="isCollectionPickerOption(option)" class="dropdown-option-rich">
              <b>{{ option.name }}</b>
              <i v-if="option.owner_username">{{
                t('filters.collectionByUser', { username: option.owner_username })
              }}</i>
            </span>
            <span v-else-if="isUserPickerOption(option)" class="dropdown-option-rich">
              {{ t('filters.userOptionPrefix') }}
              <b>{{ option.username }}</b>
            </span>
          </template>
        </MultiSelectDropdown>
      </div>
      <div class="filters-bar-actions max-sm:!gap-1">
        <div class="btn-group-forced" role="group">
          <Button
            type="button"
            variant="toolbar"
            class="ui-btn--group-item max-sm:!min-h-11 max-sm:!min-w-11 max-sm:!px-2"
            :title="t('searchForm.modes.semantic')"
            @click="toggleSemanticSearch"
          >
            <template #icon>
              <Checkbox
                class="checkmark-aqua pointer-events-none shrink-0"
                checkbox-class="pointer-events-none"
                :model-value="isSemantic"
                tabindex="-1"
                aria-hidden="true"
              />
            </template>
            <span class="text-xs select-none whitespace-nowrap">{{
              t('searchForm.modes.semantic')
            }}</span>
          </Button>
        </div>

        <div class="btn-group-forced" role="group">
          <Button
            v-if="hasAnyActiveFilters"
            type="button"
            variant="toolbar"
            class="ui-btn--group-item max-sm:!min-h-11 max-sm:!min-w-11 max-sm:!px-2"
            :title="t('filters.resetAllFilters')"
            @click="resetAllFilters"
          >
            <RotateCcw class="h-4 w-4 sm:hidden" aria-hidden="true" /><span
              class="max-sm:sr-only text-xs"
              >{{ t('filters.resetAllFilters') }}</span
            >
          </Button>
          <Button
            type="button"
            variant="toolbar"
            class="ui-btn--group-item max-sm:!min-h-11 max-sm:!min-w-11 max-sm:!px-2"
            :class="{ 'filters-expand-attention': shouldPulseExpandChevron }"
            :title="expanded ? t('filters.collapse') : t('filters.expand')"
            :aria-label="expanded ? t('filters.collapse') : t('filters.expand')"
            :aria-expanded="expanded"
            @click="toggleExpanded"
          >
            <template #icon>
              <span
                class="inline-flex shrink-0"
                :class="{ 'filters-expand-chevron-pulse': shouldPulseExpandChevron }"
              >
                <ChevronDown
                  class="h-5 w-5 shrink-0 transition-transform duration-200"
                  :class="{ 'rotate-180': expanded }"
                  :stroke-width="2"
                  aria-hidden="true"
                />
              </span>
            </template>
          </Button>
        </div>
      </div>
    </div>

    <div
      v-show="expanded"
      class="mt-3 grid grid-cols-1 gap-x-3 gap-y-4 bg-white rounded-lg shadow-sm p-4 sm:grid-cols-2"
      :class="{ 'animate-expandSection': expanded }"
    >
      <div v-if="languagesInExpandedPanel" class="flex min-w-0 flex-col">
        <label class="filters-field-label">{{ t('filters.selectLanguages') }}</label>
        <div class="relative w-full min-w-0 [&>div]:block [&>div]:w-full">
          <MultiSelectDropdown
            v-model="selectedLangs"
            :options="languages"
            :suggested-options="languageSuggestions"
            :suggested-label="t('filters.recentSuggestions')"
            :max-selected-labels="3"
            :option-value="(lang: LanguageOption) => lang.id"
            :option-label="(lang: LanguageOption) => lang.real_name"
            :search-field-keys="languageFilterSearchFieldKeys"
            :placeholder="t('filters.selectLanguages')"
            :search-placeholder="t('filters.searchLanguages')"
            :select-all-label="t('filters.selectAll')"
            :deselect-all-label="t('filters.deselectAll')"
            :empty-filter-label="t('filters.noMatches')"
            :preface="t('filters.languagesPreface')"
            full-bleed-mobile-panel
            class="w-full max-w-full"
          />
        </div>
      </div>

      <div v-if="showWordType" class="flex min-w-0 flex-col">
        <label class="filters-field-label">{{ t('filters.filterBy.wordType') }}</label>
        <div class="relative w-full min-w-0 [&>div]:block [&>div]:w-full">
          <MultiSelectDropdown
            id="cf-word-type"
            v-model="selectedWordTypes"
            :aria-label="t('filters.filterBy.wordType')"
            :options="wordTypeOptions"
            :max-selected-labels="3"
            :option-value="(type: WordTypeOption) => type.type_id"
            :option-label="(type: WordTypeOption) => type.label"
            :search-field-keys="wordTypeSearchFieldKeys"
            :placeholder="t('filters.allWordTypes')"
            :search-placeholder="t('filters.searchWordTypes')"
            :select-all-label="t('filters.selectAll')"
            :deselect-all-label="t('filters.deselectAll')"
            :empty-filter-label="t('filters.noMatches')"
            :preface="t('filters.wordTypesPreface')"
            full-bleed-mobile-panel
            trigger-class="!w-full cursor-pointer"
            class="w-full max-w-full"
          />
        </div>
      </div>
      <!-- Selma'o filter -->
      <div class="flex min-w-0 flex-col">
        <label class="filters-field-label" for="cf-selmaho">{{
          t('components.combinedFilters.filterBySelmao')
        }}</label>
        <div class="relative">
          <Input
            id="cf-selmaho"
            v-model="filters.selmaho"
            type="text"
            :placeholder="t('components.combinedFilters.placeholderSelmaho')"
            class="input-field w-full !h-6 !py-0"
            @input="debouncedFilterChange"
          />
          <IconButtonGhost
            v-if="filters.selmaho"
            class="absolute right-2 top-1/2 -translate-y-1/2"
            :aria-label="t('components.combinedFilters.clearFilter')"
            @click="clearFilter('selmaho')"
          >
            <X class="h-5 w-5" />
          </IconButtonGhost>
        </div>
      </div>

      <!-- Include authors: only when the merged collections+users picker is hidden. -->
      <div v-if="!showCollectionFilter" class="flex min-w-0 flex-col">
        <label class="filters-field-label">{{
          t('components.combinedFilters.filterByAuthors')
        }}</label>
        <div class="relative w-full min-w-0 [&>div]:block [&>div]:w-full">
          <MultiSelectDropdown
            v-model="selectedUsers"
            :options="userOptions"
            :suggested-options="includeAuthorSuggestions"
            :suggested-label="t('filters.recentSuggestions')"
            :max-selected-labels="3"
            :option-value="(user: UserHint) => user.username"
            :option-label="(user: UserHint) => user.username"
            :search-field-keys="userFilterSearchFieldKeys"
            :placeholder="t('components.combinedFilters.placeholderUsernames')"
            :search-placeholder="t('components.combinedFilters.searchUsers')"
            :select-all-label="t('filters.selectAll')"
            :deselect-all-label="t('filters.deselectAll')"
            :empty-filter-label="t('components.combinedFilters.noUsersFound')"
            class="w-full max-w-full"
            @open="onUserDropdownOpen"
            @search="onUserDropdownSearch"
          />
        </div>
      </div>

      <!-- Exclude authors (optional multi-select) -->
      <div class="flex min-w-0 flex-col">
        <label class="filters-field-label">{{
          t('components.combinedFilters.filterByExcludeAuthors')
        }}</label>
        <div class="relative w-full min-w-0 [&>div]:block [&>div]:w-full">
          <MultiSelectDropdown
            v-model="excludedUsers"
            :options="userOptions"
            :suggested-options="excludeAuthorSuggestions"
            :suggested-label="t('filters.recentSuggestions')"
            :max-selected-labels="3"
            :option-value="(user: UserHint) => user.username"
            :option-label="(user: UserHint) => user.username"
            :search-field-keys="userFilterSearchFieldKeys"
            :placeholder="t('components.combinedFilters.placeholderExcludeUsernames')"
            :search-placeholder="t('components.combinedFilters.searchUsers')"
            :select-all-label="t('filters.selectAll')"
            :deselect-all-label="t('filters.deselectAll')"
            :empty-filter-label="t('components.combinedFilters.noUsersFound')"
            class="w-full max-w-full"
            @open="onUserDropdownOpen"
            @search="onUserDropdownSearch"
          />
        </div>
      </div>

      <div class="flex min-w-0 flex-col">
        <label class="filters-field-label">{{ t('filters.filterBy.sourceLanguage') }}</label>
        <div class="relative w-full [&>div]:block [&>div]:w-full">
          <ToolbarSelectDropdown
            id="cf-source-language"
            :aria-label="t('filters.filterBy.sourceLanguage')"
            trigger-class="!w-full cursor-pointer"
          >
            <template #label>
              {{ sourceLanguageLabel }}
            </template>
            <ToolbarSelectDropdownItem
              :class="{ 'bg-gray-100': filters.source_langid === 1 }"
              @click="selectSourceLang(1)"
            >
              {{ t('filters.defaultSourceLanguage') }}
            </ToolbarSelectDropdownItem>
            <ToolbarSelectDropdownItem
              v-for="lang in languages.filter((l) => l.id !== 1)"
              :key="lang.id"
              :class="{ 'bg-gray-100': filters.source_langid === lang.id }"
              @click="selectSourceLang(lang.id)"
            >
              {{ lang.real_name }}
            </ToolbarSelectDropdownItem>
          </ToolbarSelectDropdown>
        </div>
      </div>
      <p class="text-sm text-gray-500 sm:col-span-2">{{ t('filters.regexSearchHint') }}</p>
    </div>

    <div
      v-if="graphBuildParams != null && !hideSemanticGraphMetrics"
      class="grid grid-cols-2 gap-3 rounded-lg bg-white p-3 shadow-sm sm:grid-cols-3 md:grid-cols-5"
    >
      <div class="flex min-w-0 flex-col">
        <label class="filters-field-label" for="cf-sg-min-vote">{{
          t('semanticGraph.minVote')
        }}</label>
        <Input
          id="cf-sg-min-vote"
          v-model.number="graphBuildParams.minVote"
          type="number"
          class="input-field h-8 w-full"
          min="-999"
          step="1"
        />
      </div>

      <div class="flex min-w-0 flex-col">
        <label class="filters-field-label" for="cf-sg-limit">{{
          t('semanticGraph.nodeLimit')
        }}</label>
        <Input
          id="cf-sg-limit"
          v-model.number="graphBuildParams.graphLimit"
          type="number"
          class="input-field h-8 w-full"
          min="1"
          :max="semanticGraphMaxNodes"
          step="1"
        />
      </div>

      <div class="flex min-w-0 flex-col">
        <label class="filters-field-label" for="cf-sg-k">{{ t('semanticGraph.kNeighbors') }}</label>
        <Input
          id="cf-sg-k"
          v-model.number="graphBuildParams.kNeighbors"
          type="number"
          class="input-field h-8 w-full"
          min="1"
          max="30"
          step="1"
        />
      </div>

      <div class="flex min-w-0 flex-col">
        <label class="filters-field-label" for="cf-sg-min-sim">{{
          t('semanticGraph.minPairwiseSim')
        }}</label>
        <Input
          id="cf-sg-min-sim"
          v-model.number="graphBuildParams.minPairwiseSim"
          type="number"
          class="input-field h-8 w-full"
          min="0"
          max="1"
          step="0.05"
        />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ChevronDown, RotateCcw, X } from '@lucide/vue'
import {
  Button,
  Checkbox,
  IconButtonGhost,
  Input,
  MultiSelectDropdown,
  ToolbarSelectDropdown,
  ToolbarSelectDropdownItem,
} from '@packages/ui'
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import { fetchDefinitionsTypes, getCollection, listUsers, searchCollectionsAndUsers } from '@/api'
import { useAuth } from '@/composables/useAuth'
import { useRecentSelections } from '@/composables/useRecentSelections'

import { defaultFilterLanguageTags } from '@/config/locales'
import { compactQuery, parseWordTypeIds } from '@/utils/routeQuery'
import { useI18n } from 'vue-i18n'
import type { PropType } from 'vue'
const { t, tm } = useI18n()

export type SemanticGraphBuildParams = {
  minVote: number
  graphLimit: number
  kNeighbors: number
  minPairwiseSim: number
}

const graphBuildParams = defineModel<SemanticGraphBuildParams | undefined>('graphBuildParams', {
  required: false,
})

/** Fields used for language multiselect search (values only; case-insensitive substring). */
const languageFilterSearchFieldKeys: string[] = ['tag', 'english_name', 'lojban_name', 'real_name']
/** Fields used for author multiselect search. */
const userFilterSearchFieldKeys: string[] = ['username', 'realname']
/** Fields used for the merged collections + users picker. */
const collectionUserSearchFieldKeys: string[] = ['name', 'owner_username', 'username', 'realname']
const wordTypeSearchFieldKeys: string[] = ['label', 'descriptor']

type LanguageOption = {
  id: number
  real_name: string
  english_name: string
  tag: string
  lojban_name?: string
}

type WordTypeOption = {
  type_id: number
  descriptor: string
  label: string
}

type UserHint = {
  user_id: number
  username: string
  realname?: string | null
}

type CollectionOption = {
  collection_id: number
  name: string
  description?: string | null
  owner_username?: string
}

type CollectionPickerOption = CollectionOption & { kind: 'collection' }
type UserPickerOption = UserHint & { kind: 'user' }
type PopularPickerOption = { kind: 'popular' }
type CollectionUserOption = CollectionPickerOption | UserPickerOption | PopularPickerOption

function isCollectionPickerOption(option: unknown): option is CollectionPickerOption {
  return (
    typeof option === 'object' &&
    option !== null &&
    (option as CollectionUserOption).kind === 'collection'
  )
}

function isUserPickerOption(option: unknown): option is UserPickerOption {
  return (
    typeof option === 'object' &&
    option !== null &&
    (option as CollectionUserOption).kind === 'user'
  )
}

function collectionUserOptionValue(item: CollectionUserOption): string {
  if (item.kind === 'popular') return 'popular'
  return item.kind === 'collection' ? `c:${item.collection_id}` : `u:${item.username}`
}

function collectionUserSection(item: unknown): string {
  return isUserPickerOption(item) ? 'authors' : 'collections'
}

function collectionUserSectionLabel(section: string): string {
  if (section === 'collections') return t('filters.collectionsSection')
  if (section === 'authors') return t('filters.authorsSection')
  return ''
}

function collectionUserOptionLabel(item: CollectionUserOption): string {
  if (item.kind === 'popular') return t('filters.includePopularCollections')
  return item.kind === 'collection' ? item.name : item.username
}

const props = defineProps({
  modelValue: {
    type: Object,
    default: () => ({
      selmaho: '',
      usernames: [],
      excludeUsernames: [],
      isExpanded: false,
      selectedLanguages: [],
      selectedCollections: [],
      word_type: [],
      source_langid: 1, // Default to Lojban
      isSemantic: true,
      searchInPhrases: true,
      includePopularCollections: true,
    }),
  },
  languages: {
    type: Array as PropType<LanguageOption[]>,
    required: true,
  },
  /** When true, language multiselect is only inside the expandable advanced panel (e.g. semantic graph page). */
  languagesInExpandedPanel: {
    type: Boolean,
    default: false,
  },
  /** Hide the semantic graph metrics grid (min vote, limit, …) when rendered elsewhere (e.g. below the graph). */
  hideSemanticGraphMetrics: {
    type: Boolean,
    default: false,
  },
  /** Force the Reset control visible (e.g. find-similar mode with no other filters). */
  forceShowReset: {
    type: Boolean,
    default: false,
  },
  /** Upper bound for “max nodes” on the semantic graph page (server `SEMANTIC_GRAPH_MAX_LIMIT`). */
  semanticGraphMaxNodes: {
    type: Number,
    default: 120,
  },
  /** When false, hide the collection filter (collection detail, semantic graph). */
  showCollectionFilter: {
    type: Boolean,
    default: true,
  },
})

const emit = defineEmits(['update:modelValue', 'change', 'reset'])

const auth = useAuth()
const selectedLangs = ref<LanguageOption[]>([])
const selectedUsers = ref<UserHint[]>([])
const excludedUsers = ref<UserHint[]>([])
const userOptions = ref<UserHint[]>([])
const selectedCollections = ref<CollectionOption[]>([])
const includePopularCollections = ref(true)
const collectionOptions = ref<CollectionOption[]>([])
const expanded = ref(props.modelValue.isExpanded)
const lastAutoExpandedSelmaho = ref('')
const wordTypes = ref<Array<{ type_id: number; descriptor: string }>>([])
const selectedWordTypes = ref<WordTypeOption[]>([])
const route = useRoute()
const router = useRouter()

const { recent: recentLanguages, record: recordRecentLanguage } =
  useRecentSelections<LanguageOption>('recentLanguageSelections', (lang) => lang.id)
const { recent: recentCollections, record: recordRecentCollection } =
  useRecentSelections<CollectionOption>('recentCollectionSelections', (col) => col.collection_id)
const { recent: recentIncludeAuthors, record: recordRecentIncludeAuthor } =
  useRecentSelections<UserHint>('recentIncludeAuthorSelections', (u) => u.username)
const { recent: recentExcludeAuthors, record: recordRecentExcludeAuthor } =
  useRecentSelections<UserHint>('recentExcludeAuthorSelections', (u) => u.username)
const { recent: recentCollectionUsers, record: recordRecentCollectionUser } =
  useRecentSelections<CollectionUserOption>('recentCollectionUserSelections', (item) =>
    collectionUserOptionValue(item)
  )

const languageSuggestions = computed(() => {
  const byId = new Map(props.languages.map((l) => [l.id, l]))
  return recentLanguages.value
    .map((item) => byId.get(item.id) ?? item)
    .filter((item) => item?.real_name)
    .slice(0, 3)
})

const collectionUserOptions = computed<CollectionUserOption[]>(() => [
  ...collectionOptions.value.map((c) => ({ kind: 'collection' as const, ...c })),
  ...userOptions.value.map((u) => ({ kind: 'user' as const, ...u })),
])

const selectedCollectionUsers = computed<CollectionUserOption[]>({
  get() {
    const selected: CollectionUserOption[] = []
    if (includePopularCollections.value) selected.push({ kind: 'popular' })
    selected.push(
      ...selectedCollections.value.map((c) => ({ kind: 'collection' as const, ...c })),
      ...selectedUsers.value.map((u) => ({ kind: 'user' as const, ...u }))
    )
    return selected
  },
  set(items) {
    includePopularCollections.value = items.some((item) => item.kind === 'popular')
    const collections: CollectionOption[] = []
    const users: UserHint[] = []
    for (const item of items) {
      if (item.kind === 'popular') continue
      if (item.kind === 'collection') {
        collections.push({
          collection_id: item.collection_id,
          name: item.name,
          description: item.description,
          owner_username: item.owner_username,
        })
      } else {
        users.push({
          user_id: item.user_id,
          username: item.username,
          realname: item.realname,
        })
      }
    }
    selectedCollections.value = collections
    selectedUsers.value = users
  },
})

const collectionUserSuggestions = computed(() => {
  const publicCollectionIds = new Set(collectionOptions.value.map((c) => c.collection_id))
  const mixed = recentCollectionUsers.value.length
    ? recentCollectionUsers.value
    : [
        ...recentCollections.value.map((c) => ({ kind: 'collection' as const, ...c })),
        ...recentIncludeAuthors.value.map((u) => ({ kind: 'user' as const, ...u })),
      ]
  const byKey = new Map(collectionUserOptions.value.map((o) => [collectionUserOptionValue(o), o]))
  return mixed
    .filter((item) => {
      if (item.kind !== 'collection') return true
      // Recent collection chips: only public collections returned by the picker API.
      return publicCollectionIds.has(item.collection_id)
    })
    .map((item) => byKey.get(collectionUserOptionValue(item)) ?? item)
    .filter((item) => collectionUserOptionLabel(item))
    .slice(0, 3)
})

const includeAuthorSuggestions = computed(() => {
  const byName = new Map(userOptions.value.map((u) => [u.username, u]))
  return recentIncludeAuthors.value
    .map((item) => byName.get(item.username) ?? item)
    .filter((item) => item?.username)
    .slice(0, 3)
})

const excludeAuthorSuggestions = computed(() => {
  const byName = new Map(userOptions.value.map((u) => [u.username, u]))
  return recentExcludeAuthors.value
    .map((item) => byName.get(item.username) ?? item)
    .filter((item) => item?.username)
    .slice(0, 3)
})

const USER_SEARCH_DELAY_MS = 250
const USER_LIST_PAGE_SIZE = 50
/** Empty picker open: top popular collections + recent authors (backend caches this). */
const PICKER_POPULAR_PER_KIND = 10
/** Typed search: how many of each kind to fetch. */
const PICKER_SEARCH_PER_KIND = 20
let userSearchTimer: ReturnType<typeof setTimeout> | null = null
let collectionSearchTimer: ReturnType<typeof setTimeout> | null = null

function getInitialIsSemantic(): boolean {
  const mode = route.query.mode
  if (mode !== undefined) {
    return mode === 'semantic'
  }
  if (typeof window !== 'undefined') {
    const stored = localStorage.getItem('searchMode')
    if (stored !== null) {
      return stored === 'semantic'
    }
  }
  return props.modelValue.isSemantic !== false
}

function getInitialSearchInPhrases(): boolean {
  const urlVal = route.query.searchInPhrases
  if (urlVal !== undefined) {
    return urlVal !== 'false'
  }
  if (typeof window !== 'undefined') {
    const stored = localStorage.getItem('searchInPhrases')
    if (stored !== null) {
      return stored === 'true'
    }
  }
  return props.modelValue.searchInPhrases !== false
}

const isSemantic = ref<boolean>(getInitialIsSemantic())
const searchInPhrases = ref<boolean>(getInitialSearchInPhrases())

const filters = ref({
  selmaho: props.modelValue.selmaho,
  source_langid: props.modelValue.source_langid || 1,
})

const hasSelectedWordTypes = computed(() => selectedWordTypes.value.length > 0)

const showWordType = computed(() => !filters.value.selmaho)

const sourceLanguageLabel = computed(() => {
  if (filters.value.source_langid === 1) {
    return t('filters.defaultSourceLanguage')
  }
  const lang = props.languages.find((l) => l.id === filters.value.source_langid)
  return lang ? lang.real_name : t('filters.defaultSourceLanguage')
})

function wordTypeIdsKey(types: Array<{ type_id: number }>): string {
  return types
    .map((type) => type.type_id)
    .sort((a, b) => a - b)
    .join(',')
}

function resolveWordTypes(ids: number[]): WordTypeOption[] {
  const byId = new Map(wordTypeOptions.value.map((type) => [type.type_id, type]))
  return ids.map(
    (id) =>
      byId.get(id) ?? {
        type_id: id,
        descriptor: String(id),
        label: String(id),
      }
  )
}

const wordTypeOptions = computed<WordTypeOption[]>(() =>
  wordTypes.value.map((type) => ({
    type_id: type.type_id,
    descriptor: type.descriptor,
    label: tm('filters.wordTypes')[type.descriptor] || type.descriptor,
  }))
)

const getLanguagesFromIds = (ids) => {
  return props.languages.filter((lang) => ids.includes(lang.id))
}

function parseUsernameList(value: unknown): string[] {
  if (Array.isArray(value)) {
    return value.map((v) => String(v).trim()).filter(Boolean)
  }
  if (typeof value === 'string' && value.trim()) {
    return value
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean)
  }
  return []
}

function usersFromNames(names: string[], known: UserHint[]): UserHint[] {
  const byName = new Map(known.map((u) => [u.username, u]))
  return names.map((username) => byName.get(username) ?? { user_id: 0, username })
}

function mergeUserOptions(users: UserHint[]) {
  const byName = new Map<string, UserHint>()
  for (const u of userOptions.value) byName.set(u.username, u)
  for (const u of users) byName.set(u.username, u)
  for (const u of selectedUsers.value) {
    if (!byName.has(u.username)) byName.set(u.username, u)
  }
  for (const u of excludedUsers.value) {
    if (!byName.has(u.username)) byName.set(u.username, u)
  }
  for (const u of recentIncludeAuthors.value) {
    if (!byName.has(u.username)) byName.set(u.username, u)
  }
  for (const u of recentExcludeAuthors.value) {
    if (!byName.has(u.username)) byName.set(u.username, u)
  }
  userOptions.value = [...byName.values()]
}

function parseCollectionIdList(value: unknown): number[] {
  if (Array.isArray(value)) {
    return value.map((v) => Number(v)).filter((n) => Number.isFinite(n) && n > 0)
  }
  if (typeof value === 'string' && value.trim()) {
    return value
      .split(',')
      .map((s) => Number(s.trim()))
      .filter((n) => Number.isFinite(n) && n > 0)
  }
  return []
}

function collectionsFromIds(ids: number[], known: CollectionOption[]): CollectionOption[] {
  const byId = new Map(known.map((c) => [c.collection_id, c]))
  return ids.map((id) => byId.get(id) ?? { collection_id: id, name: `#${id}` })
}

function mergeCollectionOptions(cols: CollectionOption[]) {
  const byId = new Map<number, CollectionOption>()
  for (const c of collectionOptions.value) byId.set(c.collection_id, c)
  for (const c of cols) byId.set(c.collection_id, c)
  for (const c of selectedCollections.value) {
    if (!byId.has(c.collection_id)) byId.set(c.collection_id, c)
  }
  collectionOptions.value = [...byId.values()]
  if (selectedCollections.value.length) {
    selectedCollections.value = collectionsFromIds(
      selectedCollections.value.map((c) => c.collection_id),
      collectionOptions.value
    )
  }
}

/** Drop selected collections that are not public (picker + search only allow public). */
async function pruneNonPublicSelectedCollections() {
  if (!selectedCollections.value.length) return

  const publicIds = new Set(collectionOptions.value.map((c) => c.collection_id))
  const needsLookup = selectedCollections.value.filter((c) => !publicIds.has(c.collection_id))
  if (!needsLookup.length) return

  const kept = selectedCollections.value.filter((c) => publicIds.has(c.collection_id))
  const lookups = await Promise.all(
    needsLookup.map(async (col) => {
      try {
        const response = await getCollection(col.collection_id)
        const data = response.data as {
          is_public?: boolean
          name?: string
          owner?: { username?: string }
        }
        if (!data?.is_public) return null
        return {
          collection_id: col.collection_id,
          name: data.name ?? col.name,
          owner_username: data.owner?.username ?? col.owner_username,
        }
      } catch {
        // Private, missing, or no access — omit from filter.
        return null
      }
    })
  )
  for (const col of lookups) {
    if (col) kept.push(col)
  }

  if (kept.length !== selectedCollections.value.length) {
    selectedCollections.value = kept
    mergeCollectionOptions(kept)
    emitUpdate()
  }
}

watch(
  () => props.modelValue,
  (newVal) => {
    expanded.value = newVal.isExpanded
    filters.value = {
      selmaho: newVal.selmaho,
      source_langid: newVal.source_langid || 1,
    }

    const incomingWordTypes = parseWordTypeIds(newVal.word_type)
    if (
      wordTypeIdsKey(selectedWordTypes.value) !==
      wordTypeIdsKey(resolveWordTypes(incomingWordTypes))
    ) {
      selectedWordTypes.value = resolveWordTypes(incomingWordTypes)
    }

    if (newVal.selectedLanguages?.length > 0) {
      selectedLangs.value = getLanguagesFromIds(newVal.selectedLanguages)
    }

    const includeNames = parseUsernameList(newVal.usernames ?? newVal.username)
    const excludeNames = parseUsernameList(newVal.excludeUsernames)
    if (selectedUsers.value.map((u) => u.username).join(',') !== includeNames.join(',')) {
      selectedUsers.value = usersFromNames(includeNames, userOptions.value)
    }
    if (excludedUsers.value.map((u) => u.username).join(',') !== excludeNames.join(',')) {
      excludedUsers.value = usersFromNames(excludeNames, userOptions.value)
    }
    mergeUserOptions([])

    const collectionIds = parseCollectionIdList(newVal.selectedCollections)
    if (
      selectedCollections.value.map((c) => c.collection_id).join(',') !== collectionIds.join(',')
    ) {
      selectedCollections.value = collectionsFromIds(collectionIds, collectionOptions.value)
    }
    mergeCollectionOptions([])

    const nextPopular = newVal.includePopularCollections !== false
    if (includePopularCollections.value !== nextPopular) {
      includePopularCollections.value = nextPopular
    }
  },
  { deep: true, immediate: true }
)

watch(
  () => ({
    isSemantic: props.modelValue.isSemantic,
    searchInPhrases: props.modelValue.searchInPhrases,
  }),
  (newVal) => {
    if (newVal.isSemantic !== undefined) {
      isSemantic.value = newVal.isSemantic !== false
    }
    if (newVal.searchInPhrases !== undefined && newVal.searchInPhrases !== null) {
      searchInPhrases.value = newVal.searchInPhrases !== false
    }
  }
)

const fetchWordTypes = async () => {
  try {
    const response = await fetchDefinitionsTypes()
    wordTypes.value = response.data.types
  } catch (error) {
    console.error('Error fetching word types:', error)
  }
}

onMounted(() => {
  fetchWordTypes()
  syncTogglesWithModel()
  maybeAutoExpandForSelmaho(props.modelValue.selmaho ?? '', '')
  if (props.showCollectionFilter) {
    void fetchCollectionUsers('')
  }
})

watch(
  () => auth.state.isLoggedIn,
  (loggedIn) => {
    if (loggedIn && props.showCollectionFilter) {
      void fetchCollectionUsers('')
    }
  }
)

function syncTogglesWithModel() {
  const semanticChanged =
    props.modelValue.isSemantic !== undefined && props.modelValue.isSemantic !== isSemantic.value
  const searchInPhrasesChanged =
    props.modelValue.searchInPhrases !== undefined &&
    props.modelValue.searchInPhrases !== null &&
    props.modelValue.searchInPhrases !== searchInPhrases.value

  if (semanticChanged || searchInPhrasesChanged) {
    emitUpdate()
  }
}

onBeforeUnmount(() => {
  // Clean up any pending debounce timer
  clearDebounceTimer()
  clearUserSearchTimer()
  clearCollectionSearchTimer()
})

const getDefaultLanguages = () => {
  return props.languages.filter((lang) =>
    (defaultFilterLanguageTags as readonly string[]).includes(lang.tag)
  )
}

// Debounce delay: 450ms is optimal for search inputs (400-500ms range)
// This balances responsiveness with reducing unnecessary API calls
const DEBOUNCE_DELAY = 450

// Debounce timer
let debounceTimer = null

function clearDebounceTimer() {
  if (debounceTimer) {
    clearTimeout(debounceTimer)
    debounceTimer = null
  }
}

function clearUserSearchTimer() {
  if (userSearchTimer) {
    clearTimeout(userSearchTimer)
    userSearchTimer = null
  }
}

async function fetchUsers(search = '') {
  try {
    const response = await listUsers({
      search: search.trim() || undefined,
      per_page: USER_LIST_PAGE_SIZE,
      sort_by: 'username',
      sort_order: 'asc',
    })
    mergeUserOptions((response.data.users ?? []) as UserHint[])
  } catch (error) {
    console.error('Failed to search users for author filter:', error)
  }
}

function onUserDropdownOpen() {
  if (props.showCollectionFilter) {
    void fetchCollectionUsers('')
  } else {
    void fetchUsers('')
  }
}

function onUserDropdownSearch(query: string) {
  clearUserSearchTimer()
  userSearchTimer = setTimeout(() => {
    userSearchTimer = null
    void (props.showCollectionFilter ? fetchCollectionUsers(query) : fetchUsers(query))
  }, USER_SEARCH_DELAY_MS)
}

function clearCollectionSearchTimer() {
  if (collectionSearchTimer) {
    clearTimeout(collectionSearchTimer)
    collectionSearchTimer = null
  }
}

async function fetchCollectionUsers(search = '') {
  try {
    const trimmed = search.trim()
    const response = await searchCollectionsAndUsers({
      search: trimmed || undefined,
      per_kind: trimmed ? PICKER_SEARCH_PER_KIND : PICKER_POPULAR_PER_KIND,
    })
    const items = (response.data.items ?? []) as CollectionUserOption[]
    const cols: CollectionOption[] = []
    const users: UserHint[] = []
    for (const item of items) {
      if (item.kind === 'collection') {
        cols.push({
          collection_id: item.collection_id,
          name: item.name,
          owner_username: item.owner_username,
        })
      } else if (item.kind === 'user') {
        users.push({
          user_id: item.user_id,
          username: item.username,
          realname: item.realname,
        })
      }
    }
    // Empty search: show the popular/recent top lists, not leftover search hits.
    if (!trimmed) {
      collectionOptions.value = []
      userOptions.value = []
    }
    mergeCollectionOptions(cols)
    mergeUserOptions(users)
    await pruneNonPublicSelectedCollections()
  } catch (error) {
    console.error('Failed to list collections and users for filter:', error)
  }
}

function onCollectionUserDropdownOpen() {
  void fetchCollectionUsers('')
}

function onCollectionUserDropdownSearch(query: string) {
  clearCollectionSearchTimer()
  collectionSearchTimer = setTimeout(() => {
    collectionSearchTimer = null
    void fetchCollectionUsers(query)
  }, USER_SEARCH_DELAY_MS)
}

const hasFilledAdvancedFilters = computed(() => {
  return Boolean(
    filters.value.selmaho ||
    (selectedUsers.value.length > 0 && !props.showCollectionFilter) ||
    excludedUsers.value.length > 0 ||
    hasSelectedWordTypes.value ||
    filters.value.source_langid !== 1
  )
})

const shouldPulseExpandChevron = computed(() => !expanded.value && hasFilledAdvancedFilters.value)

const hasAnyActiveFilters = computed(() => {
  return Boolean(
    props.forceShowReset ||
    selectedLangs.value.length > 0 ||
    selectedCollections.value.length > 0 ||
    selectedUsers.value.length > 0 ||
    !includePopularCollections.value ||
    hasFilledAdvancedFilters.value ||
    !isSemantic.value ||
    expanded.value
  )
})

const debouncedFilterChange = () => {
  // Clear any pending timeouts to prevent stale filter updates
  clearDebounceTimer()

  // Capture current filter values to check in timeout
  const currentFilters = {
    selmaho: filters.value.selmaho,
  }

  // Debounce the filter change - only trigger after user stops typing
  // This prevents excessive API calls while user is actively typing
  debounceTimer = setTimeout(() => {
    // Only emit if filters haven't changed (to prevent race conditions)
    if (filters.value.selmaho === currentFilters.selmaho) {
      emitUpdate()
    }
    debounceTimer = null
  }, DEBOUNCE_DELAY)
}

function selectSourceLang(id: number) {
  filters.value.source_langid = id
  emitUpdate()
}

function buildFiltersValue() {
  return {
    selmaho: filters.value.selmaho,
    usernames: selectedUsers.value.map((u) => u.username),
    excludeUsernames: excludedUsers.value.map((u) => u.username),
    isExpanded: expanded.value,
    selectedLanguages: selectedLangs.value.map((lang) => lang.id),
    selectedCollections: selectedCollections.value.map((col) => col.collection_id),
    word_type: selectedWordTypes.value.map((type) => type.type_id),
    source_langid: filters.value.source_langid || 1,
    isSemantic: isSemantic.value,
    searchInPhrases: true,
    includePopularCollections: includePopularCollections.value,
  }
}

/** Sync panel open/closed to the URL without resetting page or other search params. */
function syncExpandedQueryParam() {
  const want = expanded.value ? 'true' : undefined
  const have = route.query.isExpanded === 'true' ? 'true' : undefined
  if (want === have) return
  void router.replace({
    query: compactQuery({
      ...route.query,
      isExpanded: want,
    }),
  })
}

/** UI / v-model only — does not emit `change` (parents treat that as a search trigger). */
function emitModelOnly() {
  emit('update:modelValue', buildFiltersValue())
}

/** Real filter input change — parents update the URL and re-run search. */
const emitUpdate = () => {
  const updatedValue = buildFiltersValue()
  emit('update:modelValue', updatedValue)
  emit('change', updatedValue)
}

function maybeAutoExpandForSelmaho(newSelmaho: string, prevSelmaho: string) {
  if (newSelmaho && newSelmaho !== prevSelmaho && newSelmaho !== lastAutoExpandedSelmaho.value) {
    lastAutoExpandedSelmaho.value = newSelmaho
    if (!expanded.value) {
      expanded.value = true
      emitModelOnly()
      syncExpandedQueryParam()
    }
  }
  if (!newSelmaho) {
    lastAutoExpandedSelmaho.value = ''
  }
}

watch(
  () => props.modelValue.selmaho,
  (newSelmaho, oldSelmaho) => {
    maybeAutoExpandForSelmaho(newSelmaho ?? '', oldSelmaho ?? '')
  }
)

const clearFilter = (filterName) => {
  // Clear any pending timeouts first to prevent them from firing after clearing
  clearDebounceTimer()
  filters.value[filterName] = ''
  emitUpdate()
}

const resetAllFilters = () => {
  clearDebounceTimer()
  clearUserSearchTimer()
  clearCollectionSearchTimer()

  // Clear local advanced filters first so array watchers cannot emitUpdate()
  // with a stale word_type / selmaho / source language.
  filters.value = {
    selmaho: '',
    source_langid: 1,
  }
  expanded.value = false

  selectedWordTypes.value = []
  includePopularCollections.value = true
  selectedUsers.value = []
  excludedUsers.value = []
  selectedCollections.value = []

  const defaultLangs = getDefaultLanguages()
  selectedLangs.value = defaultLangs

  isSemantic.value = true
  searchInPhrases.value = true
  if (typeof window !== 'undefined') {
    localStorage.setItem('searchMode', 'semantic')
    localStorage.setItem('searchInPhrases', 'true')
  }

  const resetValue = {
    selmaho: '',
    usernames: [],
    excludeUsernames: [],
    isExpanded: false,
    selectedLanguages: defaultLangs.map((lang) => lang.id),
    selectedCollections: [],
    word_type: [],
    source_langid: 1,
    isSemantic: true,
    searchInPhrases: true,
    includePopularCollections: true,
  }

  emit('reset')
  emit('update:modelValue', resetValue)
  emit('change', resetValue)
}

const toggleExpanded = () => {
  expanded.value = !expanded.value
  emitModelOnly()
  syncExpandedQueryParam()
}

function togglePopularCollections() {
  includePopularCollections.value = !includePopularCollections.value
}

const toggleSemanticSearch = () => {
  isSemantic.value = !isSemantic.value
  if (typeof window !== 'undefined') {
    localStorage.setItem('searchMode', isSemantic.value ? 'semantic' : 'dictionary')
  }
  emitUpdate()
}

watch(
  selectedLangs,
  (newLangs, oldLangs) => {
    // Only emit if the actual values changed, not just reference
    if (JSON.stringify(newLangs) !== JSON.stringify(oldLangs)) {
      if (oldLangs?.length) {
        const prevIds = new Set(oldLangs.map((l) => l.id))
        for (const lang of newLangs) {
          if (!prevIds.has(lang.id)) recordRecentLanguage(lang)
        }
      }
      emitUpdate()
    }
  },
  { deep: true }
)

watch(
  selectedCollections,
  (newCols, oldCols) => {
    if (JSON.stringify(newCols) === JSON.stringify(oldCols)) return
    if (oldCols) {
      const prevIds = new Set(oldCols.map((c) => c.collection_id))
      for (const col of newCols) {
        if (!prevIds.has(col.collection_id)) {
          recordRecentCollection(col)
          recordRecentCollectionUser({ kind: 'collection', ...col })
        }
      }
      emitUpdate()
    }
  },
  { deep: true }
)

watch(
  selectedUsers,
  (next, prev) => {
    if (!prev) return
    const prevNames = new Set(prev.map((u) => u.username))
    for (const user of next) {
      if (!prevNames.has(user.username)) {
        recordRecentIncludeAuthor(user)
        recordRecentCollectionUser({ kind: 'user', ...user })
      }
    }
    emitUpdate()
  },
  { deep: true }
)

watch(
  excludedUsers,
  (next, prev) => {
    if (!prev) return
    const prevNames = new Set(prev.map((u) => u.username))
    for (const user of next) {
      if (!prevNames.has(user.username)) recordRecentExcludeAuthor(user)
    }
    emitUpdate()
  },
  { deep: true }
)

watch(includePopularCollections, (next, prev) => {
  if (prev === undefined || next === prev) return
  emitUpdate()
})

watch(
  selectedWordTypes,
  (next, prev) => {
    if (!prev) return
    if (wordTypeIdsKey(next) === wordTypeIdsKey(prev)) return
    emitUpdate()
  },
  { deep: true }
)

watch(
  () => wordTypes.value,
  () => {
    if (!selectedWordTypes.value.length) return
    const resolved = resolveWordTypes(selectedWordTypes.value.map((type) => type.type_id))
    const labelsChanged = resolved.some(
      (type, index) =>
        type.label !== selectedWordTypes.value[index]?.label ||
        type.descriptor !== selectedWordTypes.value[index]?.descriptor
    )
    if (labelsChanged) selectedWordTypes.value = resolved
  }
)

watch(
  () => filters.value.selmaho,
  (newVal) => {
    if (newVal && selectedWordTypes.value.length) {
      selectedWordTypes.value = []
    }
  }
)

// Initialize selected languages
watch(
  () => props.languages,
  (newLanguages) => {
    if (newLanguages.length > 0) {
      if (props.modelValue.selectedLanguages?.length > 0) {
        selectedLangs.value = getLanguagesFromIds(props.modelValue.selectedLanguages)
      }
    }
  },
  { immediate: true }
)
</script>

<style scoped>
.animate-expandSection {
  animation: expandSection 0.2s ease-out;
}

@keyframes expandSection {
  from {
    opacity: 0;
    transform: translateY(-10px);
  }

  to {
    opacity: 1;
    transform: translateY(0);
  }
}

.filters-expand-attention {
  border-width: 2px;
  animation: filtersExpandBorderPulse 1.4s ease-in-out infinite;
}

.filters-expand-chevron-pulse {
  color: rgb(8 145 178);
  animation: filtersExpandChevronPulse 1.2s ease-in-out infinite;
}

.filters-expand-chevron-pulse svg {
  color: inherit;
}

@keyframes filtersExpandBorderPulse {
  0%,
  100% {
    border-color: rgb(156 163 175);
    background-color: transparent;
    box-shadow: none;
  }

  50% {
    border-color: rgb(6 182 212);
    background-color: rgb(207 250 254 / 0.7);
    box-shadow: 0 0 0 3px rgb(6 182 212 / 0.35);
  }
}

@keyframes filtersExpandChevronPulse {
  0%,
  100% {
    opacity: 0.45;
    transform: scale(1);
  }

  50% {
    opacity: 1;
    transform: scale(1.28);
  }
}
</style>
