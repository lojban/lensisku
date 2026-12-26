<template>
  <div class="dictionary-entries space-y-4">
    <!-- Keep previous entries visible while search refreshes; Home scopes a content spinner. -->
    <div v-if="!error" class="grid gap-4 mb-6">
      <slot name="before" />
      <slot name="collection-matches-before" />
      <template v-if="collectionMatches.length || showGlobalDictionaryBanner">
        <div v-for="(def, index) in collectionMatches" :key="collectionCardKey(def)">
          <DefinitionCard
            :eager-content="index < 3"
            :definition="def"
            :languages="languages"
            :is-loading="props.isLoading"
            :show-score="props.showScores"
            :semantic-search="props.semanticSearch"
            :search-query="props.searchQuery"
            :show-vote-buttons="props.showVoteButtons"
            :disable-toolbar="true"
            :disable-owner-only-lock="true"
            :collections="collections"
            :collection-id="def.collection_id"
            :item-id="def.item_id"
            :expand-on-click="expandCollectionItems && !!def.item_id"
            @collection-updated="$emit('collection-updated', $event)"
            @card-activate="$emit('expand-collection-item', def)"
          />
        </div>
        <div
          v-if="showGlobalDictionaryBanner"
          class="surface-definition-compact text-sm text-gray-700"
        >
          <p class="font-medium text-gray-800">
            {{ t('home.globalDictionaryBelow') }}
          </p>
        </div>
      </template>
      <!-- Decomposition display -->
      <AlertComponent
        v-if="decomposition?.length"
        type="tip"
        :label="t('components.dictionaryEntries.decomposition')"
      >
        <div class="inline-flex items-center gap-1">
          <template v-for="(word, index) in decomposition" :key="word">
            <h2
              class="text-base font-semibold text-blue-700 hover:text-blue-800 hover:underline truncate flex-shrink-0"
            >
              <RouterLink
                :to="{
                  path: `/valsi/${word.replace(/ /g, '_')}`,
                  query: { langid: definitions[0]?.langid },
                }"
              >
                {{ word }}
              </RouterLink>
            </h2>
            <span v-if="index < decomposition.length - 1" class="text-aqua-500">+</span>
          </template>
        </div>
      </AlertComponent>
      <template v-for="(batch, batchIndex) in definitionBatches" :key="batchIndex">
        <div v-for="(def, index) in batch" v-show="isVisible(batchIndex)" :key="def.definitionid">
          <DefinitionCard
            :eager-content="batchIndex === 0 && Number(index) < 3"
            :definition="def"
            :languages="languages"
            :is-loading="props.isLoading"
            :show-score="props.showScores"
            :semantic-search="props.semanticSearch"
            :search-query="props.searchQuery"
            :show-vote-buttons="props.showVoteButtons"
            :disable-toolbar="true"
            :disable-owner-only-lock="true"
            :collections="collections"
            @collection-updated="$emit('collection-updated', $event)"
          />
        </div>
      </template>
    </div>

    <div
      v-if="!isLoading && definitions.length === 0 && collectionMatches.length === 0"
      class="text-center py-8 text-gray-600"
    >
      {{ t('components.dictionaryEntries.noEntries') }}
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import AlertComponent from '@/components/AlertComponent.vue'
import DefinitionCard from './DefinitionCard.vue'
import { useAuth } from '@/composables/useAuth'
import {
  membershipQueryFromCard,
  useCollectionMembershipCache,
} from '@/composables/useCollectionMembershipCache'
import type { CachedCollection } from '@/composables/useCollectionsCache'
import type { PropType } from 'vue'

const { t } = useI18n()
const auth = useAuth()
const { preload: preloadMembership } = useCollectionMembershipCache()
defineEmits(['collection-updated', 'expand-collection-item'])

/** Matches `DefinitionCard` / API language rows for filters. */
type DictionaryLanguageOption = {
  id: number
  real_name: string
  english_name?: string
}
type DefinitionEntry = Record<string, unknown> & {
  definitionid?: number
  langid?: number
  collection_id?: number
  item_id?: number
}

const props = defineProps({
  definitions: {
    type: Array as PropType<DefinitionEntry[]>,
    required: true,
  },
  isLoading: {
    type: Boolean,
    default: false,
  },
  error: {
    type: String,
    default: '',
  },
  languages: {
    type: Array as PropType<DictionaryLanguageOption[]>,
    required: true,
  },
  showScores: {
    type: Boolean,
    default: false,
  },
  showVoteButtons: {
    type: Boolean,
    default: true,
  },
  /** When true, hide the vector similarity badge for valsi/gloss precise matches (semantic search). */
  semanticSearch: {
    type: Boolean,
    default: false,
  },
  searchQuery: {
    type: String,
    default: '',
  },
  collections: {
    type: Array as PropType<CachedCollection[]>,
    default: () => [],
  },
  decomposition: {
    type: Array as PropType<string[]>,
    default: () => [],
  },
  collectionMatches: {
    type: Array as PropType<DefinitionEntry[]>,
    default: () => [],
  },
  /** When true, show the “global dictionary below” divider after priority hits. */
  showGlobalDictionaryBanner: {
    type: Boolean,
    default: false,
  },
  /** When true, collection-item cards expand to every matching collection item on click. */
  expandCollectionItems: {
    type: Boolean,
    default: false,
  },
})

const BATCH_SIZE = 10 // Process definitions in batches of 10
const visibleBatches = ref(new Set([0])) // Track which batches are visible

function collectionCardKey(def: DefinitionEntry): string {
  if (def.collection_id != null && def.item_id != null) {
    return `ci-${def.collection_id}-${def.item_id}`
  }
  return `d-${def.definitionid ?? 'x'}`
}

/** Drop global rows already shown in the priority (authors∪collections) section. */
const dictionaryDefinitions = computed(() => {
  const seen = new Set(
    props.collectionMatches
      .map((d) => d.definitionid)
      .filter((id): id is number => typeof id === 'number' && id > 0)
  )
  if (!seen.size) return props.definitions
  return props.definitions.filter((d) => !d.definitionid || !seen.has(d.definitionid))
})

// Split definitions into batches
const definitionBatches = computed(() => {
  const batches = []
  for (let i = 0; i < dictionaryDefinitions.value.length; i += BATCH_SIZE) {
    batches.push(dictionaryDefinitions.value.slice(i, i + BATCH_SIZE))
  }
  return batches
})

// Check if a batch should be visible
const isVisible = (batchIndex) => {
  return visibleBatches.value.has(batchIndex)
}

// Intersection Observer to load more batches as user scrolls
onMounted(() => {
  const observer = new IntersectionObserver(
    (entries) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) {
          const batchIndex = parseInt((entry.target as HTMLElement).dataset.batchIndex ?? '', 10)
          if (!visibleBatches.value.has(batchIndex)) {
            visibleBatches.value.add(batchIndex)
            // Load next batch preemptively
            if (batchIndex + 1 < definitionBatches.value.length) {
              visibleBatches.value.add(batchIndex + 1)
            }
          }
        }
      })
    },
    { rootMargin: '100px' }
  )

  // Observe each batch container
  document.querySelectorAll('[data-batch-index]').forEach((el) => {
    observer.observe(el)
  })
})

// Reset visible batches when definitions change
watch(
  () => props.definitions,
  () => {
    visibleBatches.value = new Set([0])
  },
  { deep: true }
)

watch(
  () => [auth.state.isLoggedIn, props.collectionMatches, props.definitions] as const,
  () => {
    if (!auth.state.isLoggedIn) return
    for (const def of props.collectionMatches) {
      void preloadMembership(membershipQueryFromCard(def))
    }
    for (const def of props.definitions) {
      void preloadMembership(membershipQueryFromCard(def))
    }
  },
  { immediate: true, deep: true }
)
</script>
