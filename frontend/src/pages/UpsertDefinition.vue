<template>
  <UpsertPageLayout
    ref="layoutRef"
    :title="
      isEditMode
        ? t('upsertDefinition.editTitle')
        : prefilledWord
          ? t('upsertDefinition.addTitle')
          : t('upsertDefinition.addEntryTitle')
    "
  >
    <template #trailing>
      <UpsertToolbarButton
        v-if="isValid && !isSubmitting"
        type="submit"
        form="upsert-definition-form"
        :disabled="!canCreate"
        :variant="isEditMode ? 'edit' : 'create'"
      >
        {{
          isEditMode
            ? t('upsertDefinition.updateButton')
            : prefilledWord
              ? t('upsertDefinition.addButton')
              : t('upsertDefinition.addEntryButton')
        }}
      </UpsertToolbarButton>
      <UpsertToolbarButton
        v-else-if="!isValid && !isSubmitting"
        variant="warning-orange"
        :disabled="isAnalyzing || word === '' || isHeadwordReadOnly"
        :loading="isAnalyzing"
        @click="analyzeAndScroll"
      >
        <template #icon> <Search class="h-4 w-4 shrink-0" aria-hidden="true" /> </template>
        {{ t('upsertDefinition.analyzeWordButton') }}
      </UpsertToolbarButton>
      <UpsertToolbarButton
        v-else-if="isSubmitting"
        type="button"
        :variant="isEditMode ? 'edit' : 'create'"
        disabled
      >
        {{ isEditMode ? t('upsertDefinition.updating') : t('upsertDefinition.adding')
        }}<AnimatedDots />
      </UpsertToolbarButton>
    </template>

    <p v-if="!canCreate" class="text-sm text-amber-800 mb-4" role="status">
      {{ t('creation.permissionRequired') }}
    </p>
    <PageSkeleton v-if="isEditMode && isLoading" layout="list" :rows="4" />
    <form
      v-else
      id="upsert-definition-form"
      class="space-y-4 sm:space-y-6"
      @submit.prevent="submitValsi"
    >
      <!-- Word Input and Analysis -->
      <div>
        <label for="word" class="block text-sm font-medium text-blue-700"
          >{{ t('upsertDefinition.wordLabel') }}
          <span class="text-red-500">{{ t('upsertDefinition.required') }}</span></label
        >
        <DynamicInput
          id="word"
          v-model="word"
          :aria-invalid="analysisError ? true : undefined"
          :aria-describedby="
            analysisError
              ? 'word-analysis-error'
              : showRenameNotice
                ? 'word-rename-notice'
                : undefined
          "
          :is-analyzing="isAnalyzing"
          :is-submitting="isSubmitting"
          :prefilled-word="prefilledWord"
          :readonly="isHeadwordReadOnly"
          @blur="handleWordBlur"
          @clear-analysis="clearAnalysis"
          @clear="handleWordClear"
        />
        <p v-if="showRenameNotice" id="word-rename-notice" class="mt-1 text-sm text-gray-600">
          {{ t('upsertDefinition.renameAuthorOnly') }}
        </p>
      </div>
      <AlertComponent v-if="analysisError" id="word-analysis-error" type="error" role="alert">
        {{ analysisError }}
      </AlertComponent>
      <!-- Word Type Display -->
      <div v-if="!isEditMode && sourceLangId === 1 && wordType" class="space-y-4">
        <AlertComponent type="info" :label="t('upsertDefinition.detectedTypeLabel')">
          <p class="font-semibold">{{ tm('wordTypes')[wordType] }}</p>
        </AlertComponent>
        <AlertComponent
          v-if="recommended"
          type="tip"
          :label="t('upsertDefinition.recommendedWordLabel')"
        >
          <div class="flex items-center gap-2 justify-start">
            <h2 class="font-semibold truncate">{{ recommended }}</h2>
            <Button variant="edit" type="button" @click="useRecommended">
              <ArrowRight class="h-4 w-4" /> {{ t('upsertDefinition.useThisButton') }}
            </Button>
          </div>
        </AlertComponent>
        <div v-if="problems" class="space-y-4">
          <div v-for="(issues, category) in problems" :key="category">
            <AlertComponent
              v-if="issues.length > 0"
              type="error"
              :label="
                category === 'regular'
                  ? t('upsertDefinition.similarRegularGismu')
                  : t('upsertDefinition.similarExperimentalGismu')
              "
            >
              <ul class="list-disc list-inside space-y-1">
                <li v-for="(problem, index) in issues" :key="index" class="font-semibold truncate">
                  {{ problem }}
                </li>
              </ul>
            </AlertComponent>
          </div>
        </div>
        <LujvoComponentDefinitions
          v-if="isLujvoLike && lujvoDecomposition.length"
          :decomposition="lujvoDecomposition"
          :lang-id="langId"
          :languages="languages"
        />
      </div>
      <!-- Combined Language Selectors: stacked on mobile, one row on md+ -->
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <!-- Optional Entry Language Selection (Only for new entries) -->
        <div>
          <label for="source-language" class="block text-sm font-medium text-blue-700"
            >{{ t('upsertDefinition.sourceLanguageLabel') }}
            <span class="text-red-500">{{ t('upsertDefinition.required') }}</span></label
          >
          <MultiSelectDropdown
            id="source-language"
            v-model="selectedSourceLanguage"
            single-select
            class="w-full [&_.dropdown-trigger]:h-10"
            :disabled="isLoading || isSubmitting || isEditMode || prefilledWord"
            :options="languages"
            :option-value="languageOptionValue"
            :option-label="languageOptionLabel"
            :search-field-keys="languageSearchFieldKeys"
            :placeholder="t('upsertDefinition.selectLanguagePlaceholder')"
            :search-placeholder="t('filters.searchLanguages')"
            :empty-filter-label="t('filters.noMatches')"
          />
          <p class="mt-1 text-xs text-gray-500">
            {{
              t(
                'upsertDefinition.sourceLanguageNote',
                `The language the word itself belongs to. Cannot be changed after
          creation.`
              )
            }}
          </p>
        </div>
        <!-- Language Selection -->
        <div>
          <label for="language" class="block text-sm font-medium text-blue-700"
            >{{ t('upsertDefinition.languageLabel') }}
            <span class="text-red-500">{{ t('upsertDefinition.required') }}</span></label
          >
          <MultiSelectDropdown
            id="language"
            v-model="selectedDefinitionLanguage"
            single-select
            class="w-full [&_.dropdown-trigger]:h-10"
            :class="{
              '[&_.dropdown-trigger]:border-red-500 [&_.dropdown-trigger]:focus:ring-red-500 [&_.dropdown-trigger]:focus:border-red-500':
                shouldHighlightMissing && missingFields.langId,
            }"
            :disabled="isLoading || isSubmitting"
            :options="languages"
            :option-value="languageOptionValue"
            :option-label="languageOptionLabel"
            :search-field-keys="languageSearchFieldKeys"
            :placeholder="t('upsertDefinition.selectLanguagePlaceholder')"
            :search-placeholder="t('filters.searchLanguages')"
            :empty-filter-label="t('filters.noMatches')"
          />
        </div>
      </div>
      <!-- Official assignments are inherited; community definitions edit their proposals. -->
      <div v-if="Number(sourceLangId) === 1 && showRafsiField">
        <p v-if="officialRafsi && !rafsiAuthorIsOfficial" class="mb-2 text-sm text-gray-600">
          {{ t('upsertDefinition.officialRafsiLabel') }}: {{ officialRafsi }}
        </p>
        <label for="rafsi" class="block text-sm font-medium text-blue-700">
          {{
            t(
              rafsiAuthorIsOfficial
                ? 'upsertDefinition.officialRafsiLabel'
                : 'upsertDefinition.experimentalRafsiLabel'
            )
          }}
          <span class="text-gray-500 font-normal">{{ t('upsertDefinition.optional') }}</span>
        </label>
        <Input
          id="rafsi"
          v-model="rafsi"
          type="text"
          :placeholder="t('upsertDefinition.rafsiPlaceholder')"
          class="input-field w-full"
          :disabled="isSubmitting"
        />
        <p class="mt-1 text-xs text-gray-500">{{ t('upsertDefinition.rafsiNote') }}</p>
        <AlertComponent
          v-if="rafsiOverlapWarning"
          type="warning"
          class="mt-2"
          :label="t('upsertDefinition.rafsiOverlapLabel')"
        >
          <p>{{ rafsiOverlapWarning }}</p>
        </AlertComponent>
      </div>
      <!-- Selmaho Input (cmavo / experimental cmavo only) -->
      <div v-if="showSelmahoField">
        <label for="selmaho" class="block text-sm font-medium text-blue-700">
          {{ t('upsertDefinition.selmahoLabel') }}
          <span class="text-gray-500 font-normal">{{ t('upsertDefinition.optional') }}</span>
        </label>
        <Input
          id="selmaho"
          v-model="selmaho"
          type="text"
          :placeholder="t('upsertDefinition.selmahoPlaceholder')"
          class="input-field w-full"
          :disabled="isSubmitting"
        />
        <p class="mt-1 text-xs text-gray-500">{{ t('upsertDefinition.selmahoNote') }}</p>
      </div>
      <!-- Definition Input -->
      <div>
        <div class="flex flex-wrap items-center justify-between gap-2 mb-1">
          <div class="flex flex-wrap items-center gap-2">
            <label for="definition" class="block text-sm font-medium text-blue-700"
              >{{ t('upsertDefinition.definitionLabel') }}
              <span class="text-red-500">{{ t('upsertDefinition.required') }}</span></label
            >
            <Button
              variant="empty"
              type="button"
              class="inline-flex items-center gap-1 text-xs py-0.5 px-2"
              :title="t('upsertDefinition.previewDefinitionTitle')"
              @click="openDefinitionPreview"
            >
              <Eye class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
              {{ t('upsertDefinition.previewButton') }}
            </Button>
          </div>
          <span class="text-xs text-gray-500">{{ t('upsertDefinition.requiredUnlessImage') }}</span>
        </div>
        <Textarea
          id="definition"
          v-model="definition"
          :required="!hasDefinitionImage"
          rows="8"
          :class="{
            'textarea-field': true,
            'border-red-300 focus:ring-red-500 focus:border-red-500': definitionError,
            'border-red-500 focus:ring-red-500 focus:border-red-500':
              shouldHighlightMissing && missingFields.definition && !definitionError,
            'border-blue-300 focus:ring-blue-500 focus:border-blue-500':
              !definitionError && !(shouldHighlightMissing && missingFields.definition),
          }"
          :disabled="isSubmitting"
        />
        <p v-if="definitionError" class="mt-2 text-xs sm:text-sm text-red-600">
          {{ definitionError }}
        </p>

        <p v-if="!definitionError" class="mt-2 text-xs sm:text-sm text-gray-500">
          {{ t('upsertDefinition.mathjaxNote') }}
        </p>
      </div>

      <div>
        <ImageUpload
          v-model="imageData"
          :definition-id="editDefinitionId"
          :has-existing-image="hasImage"
          :note="t('upsertDefinition.requiredUnlessDefinitionProvided')"
          @image-loaded="handleImageLoaded"
          @remove-image="handleRemoveImage"
        />
      </div>
      <!-- Notes Input -->
      <div>
        <div class="flex flex-wrap items-center gap-2 mb-1">
          <label for="notes" class="block text-sm font-medium text-blue-700">
            {{ t('upsertDefinition.notesLabel') }}
            <span class="text-gray-500 font-normal">{{ t('upsertDefinition.optional') }}</span>
          </label>
          <Button
            variant="empty"
            type="button"
            class="inline-flex items-center gap-1 text-xs py-0.5 px-2"
            :title="t('upsertDefinition.previewNotesTitle')"
            @click="openNotesPreview"
          >
            <Eye class="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
            {{ t('upsertDefinition.previewButton') }}
          </Button>
        </div>
        <Textarea
          id="notes"
          v-model="notes"
          rows="6"
          class="textarea-field"
          :disabled="isSubmitting"
        />
      </div>
      <!-- Etymology Input -->
      <div>
        <label for="etymology" class="block text-sm font-medium text-blue-700">
          {{ t('upsertDefinition.etymologyLabel') }}
          <span class="text-gray-500 font-normal">{{ t('upsertDefinition.optional') }}</span>
        </label>
        <Textarea
          id="etymology"
          v-model="etymology"
          rows="3"
          class="textarea-field"
          :disabled="isSubmitting"
        />
      </div>
      <!-- Jargon Input -->
      <div>
        <label for="jargon" class="block text-sm font-medium text-blue-700">
          {{ t('upsertDefinition.jargonLabel') }}
          <span class="text-gray-500 font-normal">{{ t('upsertDefinition.optional') }}</span>
        </label>
        <Textarea
          id="jargon"
          v-model="jargon"
          rows="2"
          class="textarea-field"
          :disabled="isSubmitting"
        />
      </div>
      <!-- Gloss Keywords -->
      <div>
        <label class="block text-sm font-medium text-blue-700 mb-2">
          {{ t('upsertDefinition.glossKeywordsLabel') }}
          <span class="text-gray-500 font-normal">{{ t('upsertDefinition.optional') }}</span>
        </label>
        <div
          v-for="(keyword, index) in glossKeywords"
          :key="'gloss' + index"
          class="flex flex-col sm:flex-row sm:flex-wrap gap-2 mb-2 items-stretch sm:items-center"
        >
          <Input
            v-model="keyword.word"
            type="text"
            :placeholder="t('upsertDefinition.keywordPlaceholder')"
            class="flex-1 input-field w-full min-w-0"
          />
          <Input
            v-model="keyword.meaning"
            type="text"
            :placeholder="t('upsertDefinition.meaningPlaceholder')"
            class="flex-1 input-field w-full min-w-0"
          />
          <div class="btn-group-forced flex flex-nowrap w-full sm:w-auto shrink-0" role="group">
            <Button
              variant="delete"
              type="button"
              class="ui-btn--group-item"
              @click="removeGlossKeyword(index)"
            >
              <CircleMinus class="h-4 w-4" /> {{ t('upsertDefinition.removeButton') }}
            </Button>
            <Button
              variant="neutral"
              type="button"
              class="ui-btn--group-item"
              @click="addGlossKeyword"
            >
              <CirclePlus class="h-4 w-4" /> {{ t('upsertDefinition.addGlossButton') }}
            </Button>
          </div>
        </div>
      </div>
      <!-- Place Keywords -->
      <div v-if="showPlaceKeywordFields">
        <label class="block text-sm font-medium text-blue-700 mb-2">
          {{ t('upsertDefinition.placeKeywordsLabel') }}
          <span class="text-gray-500 font-normal">{{ t('upsertDefinition.optional') }}</span>
        </label>
        <div
          v-for="(keyword, index) in placeKeywords"
          :key="'place' + index"
          class="flex flex-col sm:flex-row sm:flex-wrap gap-2 mb-2 items-stretch sm:items-center"
        >
          <Input
            v-model="keyword.word"
            type="text"
            :placeholder="t('upsertDefinition.keywordPlaceholder')"
            class="flex-1 input-field w-full min-w-0"
          />
          <Input
            v-model="keyword.meaning"
            type="text"
            :placeholder="t('upsertDefinition.meaningPlaceholder')"
            class="flex-1 input-field w-full min-w-0"
          />
          <div class="btn-group-forced flex flex-nowrap w-full sm:w-auto shrink-0" role="group">
            <Button
              variant="delete"
              type="button"
              class="ui-btn--group-item"
              @click="removePlaceKeyword(index)"
            >
              <CircleMinus class="h-4 w-4" /> {{ t('upsertDefinition.removeButton') }}
            </Button>
            <Button
              variant="neutral"
              type="button"
              class="ui-btn--group-item"
              @click="addPlaceKeyword"
            >
              <CirclePlus class="h-4 w-4" /> {{ t('upsertDefinition.addPlaceButton') }}
            </Button>
          </div>
        </div>
      </div>

      <div v-if="!isEditMode || (isEditMode && isAuthor)" class="mb-4">
        <label class="flex items-center space-x-2">
          <Checkbox v-model="ownerOnly" class="checkbox-toggle" />
          <span class="text-xs sm:text-sm text-gray-700"
            >{{ t('upsertDefinition.ownerOnlyLabel') }}
            <span class="text-gray-500">{{ t('upsertDefinition.optional') }}</span></span
          >
        </label>
        <p class="mt-1 text-xs sm:text-sm text-gray-500">
          {{ t('upsertDefinition.ownerOnlyNote') }}
        </p>
      </div>
    </form>
  </UpsertPageLayout>

  <ModalComponent :show="previewKind !== null" :title="previewModalTitle" @close="closePreview">
    <div
      v-if="previewKind === 'definition'"
      class="text-sm prose prose-sm max-w-none text-gray-700 overflow-y-auto"
    >
      <LazyMathJax v-if="definition.trim()" :content="definition" />
      <p v-else class="text-gray-500 text-sm">{{ t('upsertDefinition.previewEmpty') }}</p>
    </div>

    <div
      v-else-if="previewKind === 'notes'"
      class="w-full text-sm text-gray-600 bg-gray-100 p-2 rounded-md overflow-y-auto"
    >
      <h4 class="italic text-gray-600">{{ t('upsertDefinition.notesLabel') }}</h4>
      <LazyMathJax v-if="notes.trim()" :content="notes" :enable-markdown="true" />
      <p v-else class="text-gray-500 text-sm">{{ t('upsertDefinition.previewEmpty') }}</p>
    </div>
  </ModalComponent>
</template>

<script setup lang="ts">
import { invalidateActivityFeed } from '@/composables/useActivityFeed'
import { ArrowRight, Search, CirclePlus, CircleMinus, Eye } from '@lucide/vue'
import { isAxiosError } from 'axios'
import { useLocalePath } from '@/composables/useLocalePath'
import { useCreationAccess } from '@/composables/useCreationAccess'
import { useUnsavedChanges } from '@/composables/useUnsavedChanges'
import { ref, computed, onMounted, watch } from 'vue'
import PageSkeleton from '@/components/skeletons/PageSkeleton.vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'

import {
  addValsi,
  updateValsi,
  renameDefinition,
  analyzeWord,
  getLanguages,
  validateMathJax,
  getDefinition,
  linkDefinitions,
  checkRafsiOverlap,
} from '@/api'
import { Button, Checkbox, Input, MultiSelectDropdown, Textarea } from '@packages/ui'
import AlertComponent from '@/components/AlertComponent.vue'
import AnimatedDots from '@/components/AnimatedDots.vue'
import DynamicInput from '@/components/DynamicInput.vue'
import ImageUpload from '@/components/ImageUpload.vue'
import LazyMathJax from '@/components/LazyMathJax.vue'
import LujvoComponentDefinitions from '@/components/LujvoComponentDefinitions.vue'
import UpsertPageLayout from '@/components/layout/UpsertPageLayout.vue'
import UpsertToolbarButton from '@/components/layout/UpsertToolbarButton.vue'
import ModalComponent from '@/components/ModalComponent.vue'
import { useAuth } from '@/composables/useAuth'
import { useError } from '@/composables/useError'
import { useSuccessToast } from '@/composables/useSuccessToast'
import { useSeoHead } from '@/composables/useSeoHead'
import { entryPath } from '@/utils/entryPath'
import { queryStr } from '@/utils/routeQuery'
import { normalizeSearchQuery } from '@/utils/searchQueryUtils'

const props = defineProps({
  id: {
    type: String,
    required: false,
    default: null,
  },
})

const route = useRoute()
const router = useRouter()
const localePath = useLocalePath()
const auth = useAuth()
const { showError, clearError } = useError()
const { showSuccess } = useSuccessToast()
const { t, tm } = useI18n()

/** Format API warning/error codes; e.g. RAFSI_OVERLAP|word|type -> translated message; LaTeX field errors -> localized */
function formatRafsiOverlapMessage(code: string): string {
  const parts = code.split('|')
  const overlapWord = parts[1] ?? ''
  const overlapType = parts[2] ?? ''
  const message = t('upsertDefinition.rafsiOverlapWarning', {
    word: overlapWord,
    type: overlapType,
  })
  return parts[3]
    ? `${message} ${t(parts[3] === 'valsi' ? 'upsertDefinition.officialRafsiPriority' : 'upsertDefinition.experimentalRafsiProposal')}`
    : message
}

function formatDefinitionError(apiError: unknown): string {
  if (typeof apiError !== 'string') return String(apiError ?? '')
  if (apiError.startsWith('FORBIDDEN_CONSONANT_PAIR|')) {
    const [, pair, start, end] = apiError.split('|')
    return t('upsertDefinition.forbiddenConsonantPair', { pair, start, end })
  }
  if (apiError.startsWith('RAFSI_OVERLAP|') || apiError.startsWith('RAFSI_CONFLICT|')) {
    return formatRafsiOverlapMessage(apiError)
  }
  const latexPrefix = 'Invalid LaTeX/MathJax in '
  if (apiError.startsWith(latexPrefix)) {
    const after = apiError.slice(latexPrefix.length)
    const colon = after.indexOf(': ')
    const fieldKey = colon >= 0 ? after.slice(0, colon).trim() : after
    const details = colon >= 0 ? after.slice(colon + 2).trim() : ''
    const fieldLabel =
      fieldKey === 'definition'
        ? t('upsertDefinition.definitionLabel')
        : fieldKey === 'notes'
          ? t('upsertDefinition.notesLabel')
          : fieldKey === 'etymology'
            ? t('upsertDefinition.etymologyLabel')
            : fieldKey
    return t('upsertDefinition.validateErrorInField', { field: fieldLabel, details })
  }
  return apiError
}

// Form state
const word = ref('')
const analysisError = ref('')
const recommended = ref('')
const problems = ref<Record<string, string[]>>({})
const wordId = ref('')
const langId = ref('')
const sourceLangId = ref(1)
const definition = ref('')
const rafsi = ref('')
const officialRafsi = ref('')
const rafsiAuthorIsOfficial = ref(auth.state.username === 'officialdata')
const rafsiOverlapWarning = ref('')
const selmaho = ref('')
const notes = ref('')
const etymology = ref('')
const jargon = ref('')
const wordType = ref('')
const lujvoDecomposition = ref<string[]>([])
const isLujvoLike = computed(
  () => wordType.value === 'lujvo' || wordType.value === 'non-canonical lujvo'
)
const glossKeywords = ref([{ word: '', meaning: '' }])
const placeKeywords = ref([{ word: '', meaning: '' }])
const ownerOnly = ref(false)
const hasImage = ref(false)
const imageData = ref(null)
const removeImage = ref(false)

useSeoHead({ title: () => t('upsertDefinition.addEntryTitle'), robots: 'noindex, nofollow' })
// UI state
const definitionError = ref('')
const isAnalyzing = ref(false)
const isSubmitting = ref(false)
const isLoading = ref(true)
const prefilledWord = ref(false)
const isEditMode = ref(false)
const canCreate = useCreationAccess('definition', isEditMode)
const unsaved = useUnsavedChanges(
  computed(() =>
    JSON.stringify([
      word.value,
      langId.value,
      sourceLangId.value,
      definition.value,
      rafsi.value,
      selmaho.value,
      notes.value,
      etymology.value,
      jargon.value,
      wordType.value,
      glossKeywords.value,
      placeKeywords.value,
      ownerOnly.value,
      imageData.value,
      removeImage.value,
    ])
  )
)
const isAuthor = ref(false)
const originalWord = ref('')
const renameDenied = ref(false)
const isHeadwordReadOnly = computed(
  () => isEditMode.value && (!isAuthor.value || !canCreate.value || renameDenied.value)
)
const showRenameNotice = computed(() => isEditMode.value && !!originalWord.value && !isAuthor.value)
const editDefinitionId = ref(null)
const lastAnalyzedWord = ref('')
/** Matches DefinitionCard: definition = MathJax only; notes = markdown + MathJax */
const previewKind = ref<null | 'definition' | 'notes'>(null)
const layoutRef = ref<InstanceType<typeof UpsertPageLayout> | null>(null)

const previewModalTitle = computed(() => {
  if (previewKind.value === 'definition') return t('upsertDefinition.previewDefinitionTitle')
  if (previewKind.value === 'notes') return t('upsertDefinition.previewNotesTitle')
  return ''
})

const openDefinitionPreview = () => {
  previewKind.value = 'definition'
}

const openNotesPreview = () => {
  previewKind.value = 'notes'
}

const closePreview = () => {
  previewKind.value = null
}

const handleRemoveImage = () => {
  hasImage.value = false
  removeImage.value = true
  imageData.value = null
}

const handleImageLoaded = (imageObj) => {
  imageData.value = imageObj
}

// Load existing definition data
const loadDefinitionData = async (definitionId: string | number) => {
  try {
    const response = await getDefinition(definitionId)
    const def = response.data

    if (def) {
      word.value = def.valsiword
      originalWord.value = def.valsiword
      wordId.value = def.valsiid
      sourceLangId.value = def.source_langid ?? 1
      langId.value = String(def.langid)
      definition.value = def.definition
      officialRafsi.value = def.official_rafsi || ''
      rafsiAuthorIsOfficial.value = def.username === 'officialdata'
      rafsi.value =
        (rafsiAuthorIsOfficial.value ? def.official_rafsi : def.experimental_rafsi) || ''
      selmaho.value = def.selmaho || ''
      notes.value = def.notes || ''
      etymology.value = def.etymology || ''
      jargon.value = def.jargon || ''
      wordType.value = def.type_name
      ownerOnly.value = def.owner_only
      isAuthor.value = auth.state.username === def.username
      hasImage.value = def.has_image

      // Load keywords from the response
      glossKeywords.value =
        def.gloss_keywords?.length > 0 ? def.gloss_keywords : [{ word: '', meaning: '' }]

      placeKeywords.value =
        def.place_keywords?.length > 0 ? def.place_keywords : [{ word: '', meaning: '' }]

      prefilledWord.value = true
    }
  } catch (err) {
    showError(t('upsertDefinition.loadDefinitionError'))
    console.error('Error loading definition:', err)
  }
}

// Data
type LanguageOption = {
  id: number
  real_name: string
  english_name?: string
  tag?: string
  lojban_name?: string
}

const languages = ref<LanguageOption[]>([])
const languageSearchFieldKeys = ['tag', 'english_name', 'lojban_name', 'real_name']
const languageOptionValue = (option: unknown) => (option as LanguageOption).id
const languageOptionLabel = (option: unknown) => (option as LanguageOption).real_name

// Adapt the dropdown's option arrays to the scalar IDs used by the form and API.
const selectedSourceLanguage = computed<unknown[]>({
  get: () => languages.value.filter((language) => language.id === Number(sourceLangId.value)),
  set: (selection) => {
    if (selection.length) {
      sourceLangId.value = (selection[0] as LanguageOption).id
      clearAnalysis()
      if (word.value) void doAnalyzeWord()
    }
  },
})
const selectedDefinitionLanguage = computed<unknown[]>({
  get: () => languages.value.filter((language) => String(language.id) === langId.value),
  set: (selection) => {
    if (selection.length) langId.value = String((selection[0] as LanguageOption).id)
  },
})
const validationTimeout = ref(null)

// Computed
const hasDefinitionImage = computed(
  () => Boolean(imageData.value) || (hasImage.value && !removeImage.value)
)

const isValid = computed(
  () =>
    word.value &&
    langId.value &&
    (definition.value.trim() || hasDefinitionImage.value) &&
    wordType.value &&
    !definitionError.value
)

// Track missing required fields for highlighting
const missingFields = computed((): Record<string, boolean> => {
  const missing: Record<string, boolean> = {}
  // Only show missing fields if wordType is set (analysis was done)
  if (wordType.value) {
    if (!langId.value) missing.langId = true
    if (!definition.value.trim() && !hasDefinitionImage.value) missing.definition = true
  }
  return missing
})

// Check if we should highlight fields (form invalid after analysis)
const shouldHighlightMissing = computed(() => {
  return wordType.value && !isValid.value
})

// Show selmaho field for cmavo and experimental cmavo
const showSelmahoField = computed(() => {
  const t = wordType.value || ''
  return t === 'cmavo' || t === 'experimental cmavo'
})

// Only gismu/cmavo (official or experimental) may have a rafsi.
const showRafsiField = computed(() => {
  const t = wordType.value || ''
  return t === 'gismu' || t === 'experimental gismu' || t === 'cmavo' || t === 'experimental cmavo'
})

// Place keywords are not available for phrases or cmavo compounds.
const showPlaceKeywordFields = computed(() => {
  const t = wordType.value || ''
  return t !== 'phrase'
})

// Methods for keywords
const addGlossKeyword = () => {
  glossKeywords.value.push({ word: '', meaning: '' })
}

const removeGlossKeyword = (index: number) => {
  glossKeywords.value.splice(index, 1)
  if (glossKeywords.value.length === 0) {
    glossKeywords.value.push({ word: '', meaning: '' })
  }
}

const addPlaceKeyword = () => {
  placeKeywords.value.push({ word: '', meaning: '' })
}

const removePlaceKeyword = (index: number) => {
  placeKeywords.value.splice(index, 1)
  if (placeKeywords.value.length === 0) {
    placeKeywords.value.push({ word: '', meaning: '' })
  }
}

const LAST_LANG_KEY = 'lastSelectedLanguage'

const setLastLanguage = (langId: string) => {
  if (typeof window === 'undefined') return

  localStorage.setItem(LAST_LANG_KEY, langId)
}

const getLastLanguage = () => {
  if (typeof window === 'undefined') return

  return localStorage.getItem(LAST_LANG_KEY)
}

const loadLanguages = async () => {
  try {
    const response = await getLanguages()
    languages.value = response.data

    const lastLang = getLastLanguage()
    if (lastLang && !isEditMode.value) {
      langId.value = lastLang
    }
  } catch (e) {
    showError(e.response?.data?.error || t('upsertDefinition.loadLanguagesError'))
  } finally {
    isLoading.value = false
  }
}

watch(langId, (newValue) => {
  if (newValue) {
    setLastLanguage(newValue)
  }
})

// Initialization
onMounted(async () => {
  const rawRouteId = props.id ?? route.params.id
  const definitionId = Array.isArray(rawRouteId) ? rawRouteId[0] : rawRouteId
  if (definitionId) {
    isEditMode.value = true
    useSeoHead({ title: () => 'Updating entry', robots: 'noindex, nofollow' })
    editDefinitionId.value = definitionId
    await loadDefinitionData(definitionId) // This will set sourceLangId from loaded data
  } else {
    const wordFromUrl = queryStr(route.query.word)
    if (wordFromUrl) {
      const source = Number(queryStr(route.query.source_langid))
      if (Number.isSafeInteger(source) && source > 0) sourceLangId.value = source
      word.value = wordFromUrl
      prefilledWord.value = true
      await doAnalyzeWord() // Analyze prefilled word
    } else {
      const lastSearchRaw =
        typeof window !== 'undefined' ? localStorage.getItem('searchQuery') : null
      const lastSearch = normalizeSearchQuery(lastSearchRaw || '') as string
      if (lastSearch.trim()) {
        try {
          const response = await analyzeWord(lastSearch.trim())
          if (response.data?.success) {
            word.value = response.data.text
            wordType.value = response.data.word_type
            recommended.value =
              response.data.recommended && response.data.recommended !== word.value
                ? response.data.recommended
                : ''
            problems.value = response.data.problems || {}
            lujvoDecomposition.value =
              (response.data.word_type === 'lujvo' ||
                response.data.word_type === 'non-canonical lujvo') &&
              Array.isArray(response.data.decomposition)
                ? response.data.decomposition
                : []
            prefilledWord.value = true
          }
        } catch {
          // Ignore invalid or unanalyzable last search
        }
      }
      if (!prefilledWord.value) {
        sourceLangId.value = 1 // Default for completely new entry
      }
    }
    isAuthor.value = true
  }
  await loadLanguages() // Load languages after potentially setting sourceLangId

  // Handle translation pre-filling
  const translateFromId = queryStr(route.query.translate_from_def)
  if (translateFromId && !isEditMode.value) {
    try {
      const res = await getDefinition(translateFromId)
      const sourceDef = res.data
      // Pre-fill fields that might be useful
      // For now, we mainly want to ensure we don't copy the definition/language blindly
      // But maybe copying notes/keywords is helpful?
      // Let's just set the word if not already set (though it should be set by word query param)
      if (!word.value && sourceDef.valsiword) {
        word.value = sourceDef.valsiword
        prefilledWord.value = true
      }
      useSeoHead({
        title: () => t('upsertDefinition.addTranslationTitle'),
        robots: 'noindex, nofollow',
      })
    } catch (e) {
      console.error('Error loading source definition for translation:', e)
    }
  }
  unsaved.reset()
})

const clearAnalysis = () => {
  wordType.value = ''
  recommended.value = ''
  problems.value = {}
  lujvoDecomposition.value = []
  lastAnalyzedWord.value = ''
  analysisError.value = ''
  clearError()
}

const handleWordClear = () => {
  prefilledWord.value = false
  word.value = ''
  clearAnalysis()
}

const useRecommended = () => {
  if (recommended.value) {
    word.value = recommended.value
    recommended.value = ''
  }
}

const doAnalyzeWord = async () => {
  if (!word.value) return
  word.value = word.value.trim()
  if (!word.value) return
  isAnalyzing.value = true
  analysisError.value = ''

  try {
    // Match the backend's generic entry type for languages without a morphology parser.
    if (sourceLangId.value !== 1 && sourceLangId.value !== 58) {
      clearAnalysis()
      wordType.value = 'phrase'
      lastAnalyzedWord.value = word.value
      return
    }
    const response = await analyzeWord(word.value, sourceLangId.value)
    if (response.data?.success) {
      clearError()
      wordType.value = response.data.word_type
      word.value = response.data.text
      lastAnalyzedWord.value = word.value
      recommended.value =
        response.data.recommended && response.data.recommended !== word.value
          ? response.data.recommended
          : ''
      problems.value = response.data.problems || {}
      lujvoDecomposition.value =
        (response.data.word_type === 'lujvo' ||
          response.data.word_type === 'non-canonical lujvo') &&
        Array.isArray(response.data.decomposition)
          ? response.data.decomposition
          : []
    } else {
      wordType.value = ''
      recommended.value = ''
      problems.value = {}
      lujvoDecomposition.value = []
      analysisError.value =
        formatDefinitionError(response.data?.error) || t('upsertDefinition.analyzeError')
    }
  } catch (err) {
    wordType.value = ''
    recommended.value = ''
    problems.value = {}
    lujvoDecomposition.value = []
    analysisError.value =
      err.response?.status === 400 && err.response?.data?.success === false
        ? formatDefinitionError(err.response.data.error) || t('upsertDefinition.analyzeError')
        : t('upsertDefinition.analyzeErrorGeneric')
  } finally {
    isAnalyzing.value = false
  }
}

const performValidateMathJax = async () => {
  if (!definition.value) {
    definitionError.value = ''
    return
  }

  try {
    const response = await validateMathJax(definition.value)

    if (response.data.valid) {
      definitionError.value = ''
    }
  } catch (err) {
    const status = err.response?.status
    definitionError.value =
      status === 400
        ? err.response?.data?.error || t('upsertDefinition.validateError')
        : t('upsertDefinition.validationUnavailable')
  }
}

// Modified submit handler
const submitValsi = async () => {
  if (!isValid.value || isSubmitting.value || !canCreate.value) return

  try {
    await performValidateMathJax()
    if (definitionError.value) return

    isSubmitting.value = true
    clearError()

    // Filter out empty keywords
    const filteredGlossKeywords = glossKeywords.value.filter((k) => k.word.trim() !== '')
    const filteredPlaceKeywords = placeKeywords.value.filter((k) => k.word.trim() !== '')

    const requestData: Record<string, unknown> = {
      word: word.value,
      definition: definition.value,
      // Only gismu/cmavo may have a rafsi. On edit, an empty string signals clearing;
      // on add, null means no new assignment.
      rafsi: showRafsiField.value
        ? isEditMode.value
          ? rafsi.value || ''
          : rafsi.value || null
        : null,
      ...(showSelmahoField.value && { selmaho: selmaho.value?.trim() || null }),
      notes: notes.value || null,
      etymology: etymology.value || null,
      jargon: jargon.value || null,
      lang_id: parseInt(langId.value, 10),
      owner_only: ownerOnly.value,
      image: imageData.value,
      remove_image: removeImage.value,
      // Always include source_langid when adding a new definition (defaults to 1)
      ...(!isEditMode.value && { source_langid: parseInt(String(sourceLangId.value), 10) || 1 }),
    }

    // Include keywords if they're not empty and this word type supports them.
    if (filteredGlossKeywords.length > 0) {
      requestData.gloss_keywords = filteredGlossKeywords
    }
    if (showPlaceKeywordFields.value && filteredPlaceKeywords.length > 0) {
      requestData.place_keywords = filteredPlaceKeywords
    }

    let response
    if (isEditMode.value) {
      const trimmedWord = word.value.trim()
      const wordChanged =
        !isHeadwordReadOnly.value && trimmedWord !== '' && trimmedWord !== originalWord.value.trim()
      if (wordChanged) {
        analysisError.value = ''
        try {
          const renameResp = await renameDefinition(editDefinitionId.value, {
            new_word: trimmedWord,
          })
          if (!renameResp.data?.success) {
            analysisError.value =
              formatDefinitionError(renameResp.data?.error) || t('upsertDefinition.saveError')
            isSubmitting.value = false
            return
          }
          originalWord.value = renameResp.data.new_word
          word.value = renameResp.data.new_word
        } catch (error) {
          if (!isAxiosError(error) || error.response?.status !== 403) throw error
          renameDenied.value = true
          word.value = originalWord.value
          analysisError.value = t('upsertDefinition.renameForbidden')
          isSubmitting.value = false
          return
        }
      }
      response = await updateValsi(editDefinitionId.value, requestData)
    } else {
      response = await addValsi(requestData)
    }

    if (response.data.success) {
      unsaved.reset()
      invalidateActivityFeed()
      const existingWord = response.data.existing_word || false
      const warningCode = typeof response.data.warning === 'string' ? response.data.warning : ''
      if (warningCode.startsWith('RAFSI_OVERLAP|') || warningCode.startsWith('RAFSI_CONFLICT|')) {
        rafsiOverlapWarning.value = formatRafsiOverlapMessage(warningCode)
      }

      if (isEditMode.value) {
        showSuccess(t('upsertDefinition.updateSuccess'))
      } else if (existingWord) {
        showSuccess(t('upsertDefinition.existingWordNote'))
      } else {
        showSuccess(t('upsertDefinition.createSuccess'))
      }

      const newDefinitionId = response.data.definition_id || editDefinitionId.value

      // Auto-link if translation source is present
      const sourceDefId = queryStr(route.query.translate_from_def)
      if (sourceDefId && !isEditMode.value) {
        try {
          await linkDefinitions(sourceDefId, newDefinitionId)
        } catch (linkError) {
          console.error('Failed to auto-link definitions:', linkError)
          showError(t('upsertDefinition.linkError'))
        }
      }

      // Longer delay when a rafsi overlap warning is shown so it can be read.
      const redirectDelayMs = rafsiOverlapWarning.value ? 3500 : 1500
      setTimeout(() => {
        router.push(
          localePath(
            entryPath(word.value, languages.value.find((l) => l.id === sourceLangId.value)?.tag) +
              '?highlight_definition_id=' +
              newDefinitionId
          )
        )
      }, redirectDelayMs)
    } else {
      showError(formatDefinitionError(response.data.error) || t('upsertDefinition.saveError'))
      definitionError.value = ''
    }
  } catch (e) {
    showError(
      formatDefinitionError(e.response?.data?.error) || t('upsertDefinition.saveErrorGeneric')
    )
    isSubmitting.value = false
  }
}

// Watch for definition changes to validate MathJax
watch(definition, () => {
  if (validationTimeout.value) {
    clearTimeout(validationTimeout.value)
  }
  validationTimeout.value = setTimeout(() => {
    performValidateMathJax()
  }, 500)
})

let rafsiOverlapTimeout: ReturnType<typeof setTimeout> | null = null
async function refreshRafsiOverlapWarning() {
  const rafsiValue = rafsi.value.trim()
  if (!showRafsiField.value || !rafsiValue || Number(sourceLangId.value) !== 1) {
    rafsiOverlapWarning.value = ''
    return
  }

  try {
    const valsiIdNum = Number(wordId.value)
    const response = await checkRafsiOverlap({
      rafsi: rafsiValue,
      word: word.value.trim() || undefined,
      ...(Number.isFinite(valsiIdNum) && valsiIdNum > 0 ? { valsi_id: valsiIdNum } : {}),
    })
    const overlap = response.data?.overlap
    if (overlap?.word) {
      rafsiOverlapWarning.value = formatRafsiOverlapMessage(
        `RAFSI_OVERLAP|${overlap.word}|${overlap.word_type || ''}|${overlap.rafsi_source || ''}`
      )
    } else {
      rafsiOverlapWarning.value = ''
    }
  } catch (e) {
    console.error('Failed to check rafsi overlap:', e)
  }
}

watch([rafsi, word, wordId, showRafsiField, sourceLangId], () => {
  if (rafsiOverlapTimeout) {
    clearTimeout(rafsiOverlapTimeout)
  }
  rafsiOverlapTimeout = setTimeout(() => {
    void refreshRafsiOverlapWarning()
  }, 400)
})

const analyzeAndScroll = async () => {
  await doAnalyzeWord()
  layoutRef.value?.scrollToTop()
}

const handleWordBlur = () => {
  if (isEditMode.value || isAnalyzing.value || isSubmitting.value) return
  const trimmed = word.value.trim()
  if (!trimmed || trimmed === lastAnalyzedWord.value) return
  void doAnalyzeWord()
}
</script>
