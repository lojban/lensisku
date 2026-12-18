<template>
  <div class="surface-definition-compact relative" :class="{ '!pt-6': showSimilarityBadge }">
    <span v-if="showSimilarityBadge" class="badge-definition-similarity">
      {{
        t('components.definitionCard.similarity', {
          percent: Math.round(definition.similarity * 100),
        })
      }}
    </span>
    <!-- Header Section -->
    <div class="flex flex-col sm:flex-row justify-between items-start gap-4">
      <!-- Word and Type Info -->
      <div class="flex-1 w-full min-w-0 space-y-3">
        <div class="w-full flex flex-col gap-2">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div
              v-if="definition.definitionid"
              class="w-auto min-w-0 max-w-[14rem] sm:max-w-[18rem] md:max-w-[22rem]"
            >
              <h2 v-if="definition.valsiword ?? definition.word" class="link-heading-primary">
                <span
                  v-if="isValsiTruncated"
                  class="cursor-pointer"
                  :title="t('components.definitionCard.clickToSeeFullWord')"
                  @click="showValsiModal = true"
                >
                  {{ displayedValsi }}
                </span>
                <RouterLink v-else :to="valsiDefinitionLink">
                  {{ definition.valsiword ?? definition.word }}
                </RouterLink>
              </h2>
            </div>
            <div class="flex items-center gap-2 flex-wrap ml-auto">
              <ClipboardButton
                :content="
                  (
                    definition.definition + (definition.notes ? ' Notes: ' + definition.notes : '')
                  ).trim()
                "
                :title="t('components.definitionCard.copyTitle')"
              />
            </div>
          </div>

          <div
            v-if="
              isLojban &&
              definition.definitionid &&
              ((definition.type_name && showWordType) ||
                definition.selmaho ||
                definition.canonical_word)
            "
            class="flex flex-wrap items-center gap-2"
          >
            <span
              v-if="definition.type_name && showWordType"
              class="px-2 py-1 text-xs font-medium rounded-full"
              :class="getTypeClass(definition.type_name)"
            >
              {{ tm('wordTypes')[definition.type_name] }}
            </span>
            <span
              v-if="definition.canonical_word"
              class="px-2 py-1 text-xs font-medium bg-slate-50 text-slate-800 rounded-full inline-flex items-center gap-1 min-w-0 max-w-full"
            >
              <span class="text-slate-600 shrink-0">{{
                t('components.definitionCard.canonicalFormLabel')
              }}</span>
              <span
                v-if="isCanonicalTruncated"
                class="text-nav-link hover:underline cursor-pointer min-w-0 truncate"
                :title="t('components.definitionCard.clickToSeeFullWord')"
                @click="showCanonicalModal = true"
              >
                {{ displayedCanonical }}
              </span>
              <RouterLink v-else :to="canonicalWordLink" class="text-nav-link hover:underline">
                {{ definition.canonical_word }}
              </RouterLink>
            </span>
            <RouterLink
              v-if="definition.selmaho"
              :to="{ path: '/', query: selmahoLinkQuery }"
              class="badge-definition-tag badge-definition-tag--pill inline-block"
              :title="
                definition.selmaho.length > MAX_VALSI_DISPLAY_LENGTH
                  ? definition.selmaho
                  : undefined
              "
            >
              {{ displayedSelmaho }}
            </RouterLink>
          </div>
          <!-- Definition Content -->
          <div
            v-if="showExpandedFrontContent"
            class="mt-2 text-sm font-semibold text-gray-800 whitespace-pre-wrap break-words"
          >
            {{ displayedFreeContent }}
          </div>

          <div class="mt-3">
            <LazyMathJax
              :source-tag="sourceTag"
              :source-lang-id="definition.source_langid"
              :content="definition.definition"
              :enable-markdown="true"
            />
          </div>
          <!-- Notes -->
          <div v-if="definition.notes" class="mt-3 pt-2 border-t">
            <div class="text-sm text-gray-600 bg-gray-50 rounded p-2">
              <LazyMathJax
                :source-tag="sourceTag"
                :source-lang-id="definition.source_langid"
                :content="definition.notes"
                :enable-markdown="true"
              />
            </div>
          </div>
          <!-- Gloss Keywords -->
          <div
            v-if="definition.gloss_keywords && definition.gloss_keywords.length > 0"
            class="mt-3 pt-2 border-t"
          >
            <div class="flex flex-wrap gap-1">
              <span
                v-for="keyword in definition.gloss_keywords"
                :key="keyword.word"
                class="px-2 py-1 text-xs bg-blue-50 text-blue-700 rounded"
              >
                {{ keyword.word }}
              </span>
            </div>
          </div>
          <!-- Metadata Row -->
          <div class="flex flex-wrap items-center gap-2 mt-3 text-sm text-gray-500">
            <span v-if="definition.definitionid && definition.langid" class="italic text-gray-600">
              {{ getLanguageName(definition.langid ?? definition.lang_id) }}
            </span>
            <span v-if="definition.definitionid && definition.username">·</span>
            <span v-if="definition.username">
              {{ t('components.definitionCard.by') }}
              <AuthorLink :username="definition.username" :author-url="definition.author_url" />
            </span>
            <span v-if="definition.created_at && definition.username">·</span>
            <span v-if="definition.created_at"> {{ formatDate(definition.created_at) }} </span>
          </div>
        </div>
      </div>
    </div>
  </div>
  <ModalComponent
    :show="showValsiModal"
    :title="t('components.definitionCard.fullWordModalTitle')"
    @close="showValsiModal = false"
  >
    <p class="text-sm text-gray-600 mb-3">{{ t('components.definitionCard.fullWordModalHint') }}</p>
    <RouterLink
      :to="valsiDefinitionLink"
      class="text-blue-700 hover:text-blue-800 hover:underline break-words font-medium"
      @click="showValsiModal = false"
    >
      {{ definition.valsiword ?? definition.word }}
    </RouterLink>
  </ModalComponent>
  <ModalComponent
    :show="showCanonicalModal"
    :title="t('components.definitionCard.fullWordModalTitle')"
    @close="showCanonicalModal = false"
  >
    <p class="text-sm text-gray-600 mb-3">{{ t('components.definitionCard.fullWordModalHint') }}</p>
    <RouterLink
      :to="canonicalWordLink"
      class="text-blue-700 hover:text-blue-800 hover:underline break-words font-medium"
      @click="showCanonicalModal = false"
    >
      {{ definition.canonical_word }}
    </RouterLink>
  </ModalComponent>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { isSemanticPreciseMatch } from '@/utils/searchQueryUtils'
import { RouterLink } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { useLocalePath } from '@/composables/useLocalePath'
import { entryPath } from '@/utils/entryPath'
import { getTypeClass } from '@/utils/wordTypeUtils'
import LazyMathJax from './LazyMathJax.vue'
import AuthorLink from '@/components/AuthorLink.vue'
import ClipboardButton from '@/components/ClipboardButton.vue'
import ModalComponent from '@/components/ModalComponent.vue'
import type { PropType } from 'vue'

const { t, tm, locale } = useI18n()

const MAX_VALSI_DISPLAY_LENGTH = 30
const showValsiModal = ref(false)
const showCanonicalModal = ref(false)

type LanguageRow = {
  tag?: string
  id?: number
  langid?: number
  real_name?: string
  realname?: string
  lojbanname?: string
  lojban_name?: string
}

const props = defineProps({
  definition: {
    type: Object,
    required: true,
  },
  languages: {
    type: Array as PropType<LanguageRow[]>,
    required: true,
  },
  showWordType: {
    type: Boolean,
    default: true,
  },
  showScore: {
    type: Boolean,
    default: false,
  },
  semanticSearch: {
    type: Boolean,
    default: false,
  },
  searchQuery: {
    type: String,
    default: '',
  },
})

const showSimilarityBadge = computed(() => {
  if (!props.showScore || props.definition.similarity == null) return false
  if (
    props.semanticSearch &&
    props.searchQuery &&
    isSemanticPreciseMatch(props.definition, props.searchQuery)
  ) {
    return false
  }
  return true
})

const valsiWord = computed(() => props.definition.valsiword ?? props.definition.word)
const displayedValsi = computed(() =>
  valsiWord.value.length > MAX_VALSI_DISPLAY_LENGTH
    ? valsiWord.value.slice(0, MAX_VALSI_DISPLAY_LENGTH) + '…'
    : valsiWord.value
)
const isValsiTruncated = computed(() => valsiWord.value.length > MAX_VALSI_DISPLAY_LENGTH)
const canonicalWord = computed(() => props.definition.canonical_word ?? '')
const displayedCanonical = computed(() =>
  canonicalWord.value.length > MAX_VALSI_DISPLAY_LENGTH
    ? canonicalWord.value.slice(0, MAX_VALSI_DISPLAY_LENGTH) + '…'
    : canonicalWord.value
)
const isCanonicalTruncated = computed(() => canonicalWord.value.length > MAX_VALSI_DISPLAY_LENGTH)
const canonicalWordLink = computed(() => ({
  path: `/valsi/${encodeURIComponent(canonicalWord.value.replace(/ /g, '_'))}`,
}))
const localePath = useLocalePath()
const sourceTag = computed(
  () => props.languages.find((l) => l.id === props.definition.source_langid)?.tag
)
const isLojban = computed(() => (props.definition.source_langid ?? 1) === 1)
const valsiDefinitionLink = computed(() =>
  props.definition.definitionid
    ? localePath(entryPath(valsiWord.value, sourceTag.value)) +
      '?highlight_definition_id=' +
      props.definition.definitionid
    : '#'
)
const displayedFreeContent = computed(() => {
  const raw = props.definition.free_content_front || props.definition.word || ''
  return raw
})
const showExpandedFrontContent = computed(
  () => !props.definition.definitionid && displayedFreeContent.value.trim().length > 0
)
const displayedSelmaho = computed(() => {
  const s = props.definition.selmaho || ''
  return s.length > MAX_VALSI_DISPLAY_LENGTH ? s.slice(0, MAX_VALSI_DISPLAY_LENGTH) + '…' : s
})

const selmahoLinkQuery = computed(() => ({
  selmaho: props.definition.selmaho,
}))

const getLanguageName = (langId: number) => {
  const lang = props.languages.find((l) => (l.langid ?? l.id) === langId)
  if (!lang) return ''
  if (locale.value === 'jbo') {
    return lang.lojbanname || lang.lojban_name || lang.realname || lang.real_name || ''
  }
  return lang.realname || lang.real_name || ''
}

const formatDate = (dateString: string) => {
  const date = new Date(dateString)
  return new Intl.DateTimeFormat('en-US', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  }).format(date)
}
</script>
