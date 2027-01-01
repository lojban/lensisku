<template>
  <div
    ref="studyPage"
    class="classic-study flex min-h-0 flex-1 flex-col overflow-y-auto px-3 pt-3"
    :class="{ 'pt-for-anon-banner': anonBannerVisible }"
  >
    <AnonymousProgressBanner
      v-if="cardsAnsweredInSession >= 4"
      position="top"
      @visible="anonBannerVisible = $event"
    />
    <h1 class="sr-only">{{ t('flashcardStudy.title') }}</h1>
    <header class="page-header-study-strip shrink-0 max-sm:!p-2 max-sm:!mb-2">
      <div class="flex w-full min-w-0 items-center gap-2 sm:gap-4">
        <!-- Same cover chrome as CollectionPageHeader — plain link, not ui-btn (Aqua/Flat pills crush the thumb). -->
        <RouterLink
          v-if="collectionCoverDisplayUrl"
          :to="flashcardCollectionUrl"
          class="inline-flex h-full min-h-0 max-w-full shrink-0 self-stretch items-stretch border-0 bg-transparent p-0 no-underline"
          :aria-label="
            collectionMeta?.name
              ? t('collectionDetail.coverLightboxDialog', { name: collectionMeta.name })
              : t('flashcardStudy.title')
          "
        >
          <div class="collection-header-logo max-sm:!size-10">
            <div
              class="collection-header-cover-thumb"
              role="img"
              :aria-label="
                collectionMeta?.name
                  ? t('collectionDetail.coverImageAlt', { name: collectionMeta.name })
                  : t('flashcardStudy.title')
              "
              :style="{ backgroundImage: `url(${collectionCoverDisplayUrl})` }"
            />
          </div>
        </RouterLink>
        <div
          v-else
          class="collection-header-logo-placeholder shrink-0 max-sm:!size-10 sm:min-h-[4.5rem]"
          aria-hidden="true"
        >
          <PlayingCardsFanIcon class="h-8 w-8" />
        </div>

        <div class="min-w-0 flex-1 text-sm leading-tight">
          <p v-if="collectionMeta?.name" class="truncate font-medium" :title="collectionMeta.name">
            {{ collectionMeta.name }}
          </p>
          <p class="text-gray-600" :class="{ 'max-sm:sr-only': collectionMeta?.name }">
            {{ t('flashcardStudy.remainingCards', { count: remainingCards.length }) }}
          </p>
        </div>
        <div
          class="flex shrink-0 items-center gap-1.5 [&_button]:!h-10 max-sm:[&_button]:!w-10 max-sm:[&_button]:!px-0"
        >
          <Button
            v-if="currentCard"
            variant="neutral"
            :aria-label="t('flashcardStudy.wavesButton')"
            :title="t('flashcardStudy.wavesButton')"
            @click="openWavesModal"
          >
            <MessagesSquare class="size-4" aria-hidden="true" />
            <span class="hidden lg:inline">{{ t('flashcardStudy.wavesButton') }}</span>
          </Button>
          <Button
            v-if="currentCard"
            variant="empty"
            :aria-label="t('flashcardStudy.snooze')"
            :title="t('flashcardStudy.snooze')"
            :disabled="isSubmitting || !!pendingGradeCommit"
            @click="snoozeCard"
          >
            <AlarmClock class="size-4" aria-hidden="true" />
            <span class="hidden lg:inline">{{ t('flashcardStudy.snooze') }}</span>
          </Button>
          <Button
            variant="cancel"
            :aria-label="t('flashcardStudy.endSession')"
            :title="t('flashcardStudy.endSession')"
            :disabled="isSubmitting"
            @click="endSession"
          >
            <X class="size-4" aria-hidden="true" />
            <span class="hidden lg:inline">{{ t('flashcardStudy.endSession') }}</span>
          </Button>
        </div>
      </div>
    </header>
    <!-- Loading State -->
    <div v-if="isLoading" class="flex justify-center py-8">
      <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600" />
    </div>
    <div
      v-else-if="loadFailed"
      role="alert"
      class="space-y-3 rounded-lg border bg-white p-4 text-center"
    >
      <p>{{ t('flashcardStudy.couldNotLoad') }}</p>
      <Button variant="read" class="!h-10" @click="startStudy">{{
        t('flashcardStudy.retry')
      }}</Button>
    </div>
    <!-- No Cards State -->
    <div
      v-else-if="!currentCard && remainingCards.length === 0"
      class="text-center py-12 bg-white rounded-lg border"
    >
      <h3 class="text-lg font-medium text-gray-800 mb-2">
        {{ sessionCapReached ? t('flashcardStudy.sessionDone') : t('flashcardStudy.allCaughtUp') }}
      </h3>

      <p class="text-gray-600 mb-4">
        {{
          sessionCapReached
            ? t('flashcardStudy.sessionDoneHint', { count: cardsShown })
            : t('flashcardStudy.allReviewed')
        }}
      </p>

      <div class="flex justify-center">
        <Button
          ref="returnToDeckButtonRef"
          variant="read"
          class="w-auto !h-10 text-base shadow-sm"
          @click="router.push(returnToUrl)"
        >
          {{
            levelIdParam != null
              ? t('flashcardStudy.returnToLevels')
              : t('flashcardStudy.returnToDeck')
          }}
        </Button>
      </div>
    </div>
    <!-- Current Card -->
    <div v-else-if="currentCard" class="study-session-layout">
      <div class="study-session-scroll-area">
        <!-- Card Display -->
        <div class="study-card-panel bg-white border rounded-lg p-4 sm:p-6">
          <!-- Progress indicator -->
          <div
            v-for="progress in currentCard.progress"
            :key="progress.card_side"
            class="flex justify-between items-center mb-4 text-xs sm:text-sm text-gray-600"
          >
            <span>{{
              t('flashcardStudy.cardOfTotal', {
                current: isCappedSession ? cardsShown : totalCards - remainingCards.length,
                total: isCappedSession ? Math.min(totalCards, STUDY_SESSION_MAX_CARDS) : totalCards,
              })
            }}</span>
            <span :class="getStatusClass(progress.status)">
              {{ progress.card_side }}: {{ progress.status }}
            </span>
          </div>
          <!-- Card content -->
          <div class="flex flex-col gap-4">
            <div
              v-if="currentCard.flashcard.definition_language_id"
              class="text-sm text-gray-600 text-center"
            >
              {{
                t('flashcardStudy.definitionLanguage', {
                  language: getLanguageName(currentCard.flashcard.definition_language_id),
                })
              }}
            </div>
            <!-- Canonical Comparison Indicator for Fill-in Mode -->
            <div
              v-if="isFillInLikeMode && currentCard.flashcard.use_canonical_comparison"
              class="badge-streak-success"
            >
              <CheckCircle2 class="h-3.5 w-3.5" />
              <span>{{ t('flashcardStudy.canonicalComparisonEnabled') }}</span>
            </div>
            <!-- Question -->
            <!-- For quiz mode prefer question_text when present -->
            <!-- Display Word/Front for 'direct' side -->

            <div v-if="currentCard.progress[0].card_side === 'direct'">
              <div class="flex items-center justify-center gap-2">
                <h3 class="text-2xl font-bold text-gray-800">
                  {{
                    currentCard.flashcard.question_text ??
                    currentCard.flashcard.word ??
                    currentCard.flashcard.free_content_front
                  }}
                </h3>
                <AudioPlayer
                  v-if="currentCard.flashcard.sound_url"
                  :key="'q-' + currentCard.flashcard.id"
                  ref="questionAudioPlayerRef"
                  :url="currentCard.flashcard.sound_url"
                  :collection-id="
                    currentCard.flashcard.sound_url?.startsWith?.('/api/')
                      ? currentCard.flashcard.collection_id
                      : undefined
                  "
                  :item-id="
                    currentCard.flashcard.sound_url?.startsWith?.('/api/')
                      ? currentCard.flashcard.item_id
                      : undefined
                  "
                  :suppress-play-errors="true"
                />
              </div>

              <div v-if="currentCard.flashcard.has_front_image" class="mt-4 flex justify-center">
                <img
                  :src="`/api/collections/${currentCard.flashcard.collection_id}/items/${currentCard.flashcard.item_id}/image/front`"
                  class="h-48 max-w-full rounded-lg object-contain bg-gray-100"
                  :alt="t('flashcardStudy.frontImage')"
                />
              </div>
            </div>
            <!-- Display Definition/Back for 'reverse' side -->
            <div v-else>
              <div class="text-center text-gray-800 text-2xl">
                <LazyMathJax
                  eager
                  :content="
                    currentCard.flashcard.question_text ??
                    currentCard.flashcard.definition ??
                    currentCard.flashcard.free_content_back
                  "
                />
                <div v-if="currentCard.flashcard.has_back_image" class="mt-4 flex justify-center">
                  <img
                    :src="`/api/collections/${currentCard.flashcard.collection_id}/items/${currentCard.flashcard.item_id}/image/back`"
                    class="h-48 max-w-full rounded-lg object-contain bg-gray-100"
                    :alt="t('flashcardStudy.backImage')"
                  />
                </div>
              </div>
            </div>
            <!-- Quiz: multiple-choice options (text or image) -->
            <div
              v-if="
                isQuizMode &&
                !quizResult &&
                (currentCard.flashcard.quiz_options?.length || quizImageOptions?.length)
              "
              class="mt-4"
            >
              <p class="text-sm text-gray-600 text-center mb-3">
                {{ t('flashcardStudy.selectOption') }}
              </p>

              <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 sm:gap-3">
                <template v-if="quizImageOptions?.length">
                  <Button
                    v-for="opt in quizImageOptions"
                    :key="opt.id"
                    variant="neutral"
                    type="button"
                    class="study-quiz-option-flashcard-image"
                    :disabled="isSubmitting"
                    @click="submitQuizOption(opt.id)"
                  >
                    <img
                      :src="opt.imageUrl"
                      class="w-full h-24 sm:h-28 object-contain rounded-lg"
                      :alt="opt.id"
                    />
                  </Button>
                </template>
                <Button
                  v-for="(opt, idx) in currentCard.flashcard.quiz_options"
                  v-else
                  :key="idx"
                  variant="neutral"
                  type="button"
                  class="study-quiz-option-flashcard-text !h-auto !min-h-11 !rounded-xl !py-2 [&>span]:min-w-0 [&>span]:!whitespace-normal [overflow-wrap:anywhere]"
                  :disabled="isSubmitting"
                  @click="submitQuizOption(opt)"
                >
                  <LazyMathJax eager :content="opt" />
                </Button>
              </div>
            </div>
            <!-- Answer Input (typed fill-in) -->
            <div v-if="isFillInMode" class="mt-4">
              <Textarea
                ref="fillInTextareaRef"
                v-model="userAnswer"
                type="text"
                rows="1"
                class="textarea-field w-full text-center text-xl"
                :placeholder="t('flashcardStudy.typeAnswer')"
                :disabled="isSubmitting || !!fillinResult"
                @keydown.enter.prevent="() => submitAnswer()"
              />
            </div>
            <!-- Word-bank assemble -->
            <div v-if="isWordbankMode" class="mt-4 space-y-3">
              <LingoWordbankPanel
                mode="line"
                :bank="wordbankChips"
                :selected-ids="wordbankSelectedIds"
                :disabled="isSubmitting || !!fillinResult"
                :placeholder="t('flashcardStudy.assembleAnswerHint')"
                :aria-label="t('flashcardStudy.assembleAnswer')"
                @unpick="unpickWordbankChip"
              />
              <LingoWordbankPanel
                mode="bank"
                :bank="wordbankChips"
                :selected-ids="wordbankSelectedIds"
                :disabled="isSubmitting || !!fillinResult"
                :aria-label="t('flashcardStudy.wordBank')"
                @pick="pickWordbankChip"
              />
            </div>
            <div
              v-if="quizResult || isFillinCorrect"
              role="status"
              class="flex flex-col gap-4 pt-4 border-t text-center"
            >
              <p
                class="flex items-center justify-center gap-1 text-lg font-semibold"
                :class="gradeCorrect ? 'text-green-600' : 'text-red-600'"
              >
                <CheckCircle2 v-if="gradeCorrect" class="size-5" aria-hidden="true" />
                {{
                  gradeCorrect
                    ? t('flashcardStudy.answerCorrect')
                    : t('flashcardStudy.answerIncorrect')
                }}
              </p>
              <p v-if="!gradeCorrect && quizResult?.message" class="text-gray-700">
                {{ quizResult.message }}
              </p>
            </div>
            <!-- Answer Display (shown after revealing, or after fill-in when incorrect) -->
            <div
              v-if="(showAnswer || (fillinResult && !isFillinCorrect)) && !quizResult"
              class="flex flex-col gap-4 pt-4 border-t"
            >
              <div class="prose max-w-none text-center text-lg">
                <h4 class="text-sm text-center text-gray-700 mb-2">
                  {{ t('flashcardStudy.correctAnswer') }}
                </h4>
                <!-- Show the OTHER side as the correct answer -->
                <template v-if="currentCard.progress[0].card_side === 'direct'">
                  <!-- If question was front/word, show back/definition -->
                  <LazyMathJax
                    eager
                    :content="
                      currentCard.flashcard.definition ?? currentCard.flashcard.free_content_back
                    "
                  />
                  <div v-if="currentCard.flashcard.has_back_image" class="mt-4 flex justify-center">
                    <img
                      :src="`/api/collections/${currentCard.flashcard.collection_id}/items/${currentCard.flashcard.item_id}/image/back`"
                      class="h-48 max-w-full rounded-lg object-contain bg-gray-100"
                      :alt="t('flashcardStudy.backImage')"
                    />
                  </div>
                </template>
                <template v-else>
                  <!-- If question was back/definition, show front/word -->
                  <div class="flex items-center justify-center gap-2">
                    <span>{{
                      currentCard.flashcard.word ?? currentCard.flashcard.free_content_front
                    }}</span>
                    <AudioPlayer
                      v-if="currentCard.flashcard.sound_url"
                      ref="answerAudioPlayerRef"
                      :url="currentCard.flashcard.sound_url"
                      :collection-id="
                        currentCard.flashcard.sound_url?.startsWith?.('/api/')
                          ? currentCard.flashcard.collection_id
                          : undefined
                      "
                      :item-id="
                        currentCard.flashcard.sound_url?.startsWith?.('/api/')
                          ? currentCard.flashcard.item_id
                          : undefined
                      "
                      :suppress-play-errors="true"
                    />
                  </div>

                  <div
                    v-if="showCanonicalForm"
                    class="mt-3 pt-3 border-t flex flex-col gap-1.5 text-center"
                  >
                    <div
                      class="flex items-center justify-center gap-2 text-xs font-semibold text-gray-400 uppercase tracking-wider"
                    >
                      <EqualApproximately class="h-3.5 w-3.5 text-blue-400" />
                      <span>{{ t('components.definitionCard.canonicalLabel') }}</span>
                    </div>

                    <div class="code-snippet-surface inline-block mx-auto">
                      {{ currentCard.flashcard.canonical_form }}
                    </div>
                  </div>

                  <div
                    v-if="currentCard.flashcard.has_front_image"
                    class="mt-4 flex justify-center"
                  >
                    <img
                      :src="`/api/collections/${currentCard.flashcard.collection_id}/items/${currentCard.flashcard.item_id}/image/front`"
                      class="h-48 max-w-full rounded-lg object-contain bg-gray-100"
                      :alt="t('flashcardStudy.frontImage')"
                    />
                  </div>
                </template>
              </div>
              <!-- Display Notes only when showing the definition side -->
              <div
                v-if="currentCard.flashcard.notes && currentCard.progress[0].card_side === 'direct'"
              >
                <h4 class="text-sm font-medium text-gray-700 mb-2">
                  {{ t('flashcardStudy.notes') }}
                </h4>
                <LazyMathJax eager :content="currentCard.flashcard.notes" :enable-markdown="true" />
              </div>
            </div>
          </div>
          <div
            v-if="showInlineAction"
            class="sticky bottom-0 z-10 flex flex-col items-center gap-2 bg-white pt-4 pb-2"
          >
            <p v-if="actionFailed" role="alert" class="text-sm text-center text-rose-700">
              {{ t('flashcardStudy.actionFailed') }}
            </p>
            <Button
              v-if="isJustInformationMode"
              variant="read"
              class="!h-11 max-w-full"
              :disabled="isSubmitting"
              @click="submitAnswer(4)"
            >
              <Check class="h-4 w-4" aria-hidden="true" />
              {{ t('flashcardStudy.continue') }}
            </Button>
            <Button
              v-else
              ref="nextCardButtonRef"
              variant="read"
              class="!h-11 max-w-full"
              :disabled="isSubmitting"
              @click="advanceGradedCard()"
            >
              {{
                remainingCards.length ? t('flashcardStudy.nextCard') : t('flashcardStudy.continue')
              }}
            </Button>
          </div>
        </div>
      </div>

      <div v-if="!showInlineAction && (actionFailed || !isQuizMode)" class="study-controls-dock">
        <div class="study-controls-surface bg-white border rounded-lg p-2 sm:p-4 w-full">
          <p v-if="actionFailed" role="alert" class="text-sm text-center text-rose-700">
            {{ t('flashcardStudy.actionFailed') }}
          </p>
          <!-- Review Controls (quiz mode uses option buttons in card, no extra button) -->
          <div
            v-if="!showAnswer && !fillinResult && !quizResult && !isQuizMode"
            class="flex justify-center px-4"
          >
            <Button
              v-if="isFillInLikeMode"
              variant="read"
              class="w-auto !h-auto px-5 py-2.5 rounded-xl text-sm shadow-sm"
              :disabled="isSubmitting || !userAnswer.trim()"
              @click="submitAnswer()"
            >
              {{ t('flashcardStudy.submitAnswer') }}
            </Button>
            <Button
              v-else
              ref="showAnswerButtonRef"
              variant="read"
              size="lg"
              class="w-auto shadow-sm"
              @click="revealAnswerAndPlayAudio"
            >
              {{ t('flashcardStudy.showAnswer') }}
            </Button>
          </div>
          <!-- Rating buttons (for non-fill-in modes after showing answer) -->
          <div
            v-else-if="showAnswer && !isFillInLikeMode && !isJustInformationMode"
            class="flex flex-col gap-1 sm:gap-2"
          >
            <h4 class="text-sm font-medium text-center text-gray-700">
              {{ t('flashcardStudy.howWellRemembered') }}
            </h4>

            <div class="flex justify-center sm:px-6">
              <div class="w-full max-w-xl">
                <div class="grid grid-cols-3 gap-2">
                  <IconButton
                    :button-classes="'ui-btn--error !w-full !min-w-0 !px-1 max-sm:!text-xs sm:min-w-[120px]'"
                    content-layout="stacked"
                    :disabled="isSubmitting"
                    :label="`${t('flashcardStudy.forgot')} (1)`"
                    @click="submitAnswer(1)"
                  >
                    <template #icon>
                      <Loader2 v-if="isSubmitting" class="h-4 w-4 shrink-0 animate-spin" />
                      <XCircle v-else class="h-4 w-4 shrink-0" />
                    </template>
                  </IconButton>
                  <IconButton
                    :button-classes="'ui-btn--warning !w-full !min-w-0 !px-1 max-sm:!text-xs sm:min-w-[120px]'"
                    content-layout="stacked"
                    :disabled="isSubmitting"
                    :label="`${t('flashcardStudy.good')} (2)`"
                    @click="submitAnswer(3)"
                  >
                    <template #icon>
                      <Loader2 v-if="isSubmitting" class="h-4 w-4 shrink-0 animate-spin" />
                      <Smile v-else class="h-4 w-4 shrink-0" />
                    </template>
                  </IconButton>
                  <IconButton
                    :button-classes="'ui-btn--success !w-full !min-w-0 !px-1 max-sm:!text-xs sm:min-w-[120px]'"
                    content-layout="stacked"
                    :disabled="isSubmitting"
                    :label="`${t('flashcardStudy.easy')} (3)`"
                    @click="submitAnswer(4)"
                  >
                    <template #icon>
                      <Loader2 v-if="isSubmitting" class="h-4 w-4 shrink-0 animate-spin" />
                      <Check v-else class="h-4 w-4 shrink-0" />
                    </template>
                  </IconButton>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
  <ModalComponent
    :show="showWavesModal"
    :title="t('flashcardStudy.wavesModalTitle', { id: currentFlashcardId })"
    @close="showWavesModal = false"
  >
    <div v-if="currentCard?.flashcard?.id" class="pt-1">
      <CommentList
        :collection-id="currentCard.flashcard.collection_id"
        :definition-link-id="currentCard.flashcard.id"
        :initial-subject="currentFlashcardTag"
        :embedded="true"
      />
    </div>
  </ModalComponent>
</template>

<script setup lang="ts">
import { isTypingInEditable } from '@/utils/isEditableTarget'
import {
  AlarmClock,
  X,
  XCircle,
  Check,
  Smile,
  Loader2,
  CheckCircle2,
  EqualApproximately,
  MessagesSquare,
} from '@lucide/vue'
import { ref, onMounted, computed, watch, nextTick, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import AnonymousProgressBanner from '@/components/AnonymousProgressBanner.vue'
import ModalComponent from '@/components/ModalComponent.vue'
import { Button, IconButton, PlayingCardsFanIcon, Textarea } from '@packages/ui'

import {
  getDueCards,
  reviewFlashcard,
  getLanguages,
  submitFillinAnswer,
  submitQuizAnswer,
  getFlashcards,
  snoozeFlashcard,
  getLevelCards,
  getLevels,
  getCollectionFlashcardsPublic,
  getCollection,
  getCollectionImage,
} from '@/api'
import { STUDY_SESSION_MAX_CARDS, studySessionRoom } from '@/config/studyConstants'
import LazyMathJax from '@/components/LazyMathJax.vue'
import AudioPlayer from '@/components/AudioPlayer.vue'
import LingoWordbankPanel from '@/components/LingoWordbankPanel.vue'
import CommentList from '@/pages/CommentList.vue'
import { expectedFillinLikeAnswer, type WordbankChip } from '@/utils/wordbank'
import { useSeoHead } from '@/composables/useSeoHead'
import { useAuth } from '@/composables/useAuth'
import { useAnonymousProgress, type LevelProgressData } from '@/composables/useAnonymousProgress'
import { queryStr } from '@/utils/routeQuery'

const ANON_BANNER_ANSWERED_KEY = 'lensisku_study_cards_answered'
const anonBannerVisible = ref(false)
const cardsAnsweredInSession = ref(0)

const { t } = useI18n()

const route = useRoute()
const router = useRouter()
const auth = useAuth()
const {
  getProgress,
  saveLevelProgress,
  isLevelUnlockedForAnon,
  resolveAndRememberActiveLevelId,
  setActiveLevelId,
} = useAnonymousProgress()

const levelIdParam = computed((): number | null => {
  const s = queryStr(route.query.levelId)
  if (!s) return null
  const n = parseInt(s, 10)
  return Number.isNaN(n) ? null : n
})
const isAnonLevelMode = computed(() => !auth.state.isLoggedIn && levelIdParam.value != null)
const isAnonNoLevelsMode = ref(false) // anon studying collection with no levels (uses public flashcards)
const anonLevelMeta = ref(null) // { min_cards, min_success_rate } when in anon level mode

const collectionIdParam = computed(() => queryStr(route.params.collectionId))

/** Set when GET /collections/:id succeeds (for cover image + alt text). */
const collectionMeta = ref<{ name?: string; has_cover_image?: boolean } | null>(null)

const collectionCoverDisplayUrl = computed(() => {
  const cid = collectionIdParam.value
  if (!cid || !collectionMeta.value?.has_cover_image) return null
  return getCollectionImage(cid, { cached: true })
})

async function fetchCollectionMeta() {
  const cid = collectionIdParam.value
  if (!cid) return
  try {
    const res = await getCollection(cid)
    collectionMeta.value = {
      name: res.data.name,
      has_cover_image: res.data.has_cover_image,
    }
  } catch {
    collectionMeta.value = null
  }
}

const returnToUrl = computed(() => {
  const cid = collectionIdParam.value
  if (levelIdParam.value != null) return `/collections/${cid}/lingo/levels`
  return `/collections/${cid}/flashcards`
})

const flashcardCollectionUrl = computed(() => {
  const cid = collectionIdParam.value
  return `/collections/${cid}/flashcards`
})

const studyPage = ref<HTMLElement | null>(null)
const isLoading = ref(true)
const loadFailed = ref(false)
const actionFailed = ref(false)
const remainingCards = ref([])
const currentCard = ref(null)
const showAnswer = ref(false)
const totalCards = ref(0)
/** Open "Study now" sessions (no level, no single card) stop after STUDY_SESSION_MAX_CARDS. */
const singleCardSession = ref(false)
const isCappedSession = computed(() => levelIdParam.value == null && !singleCardSession.value)
const cardsShown = ref(0)
const sessionCapReached = ref(false)
const showAnswerButtonRef = ref(null)
const nextCardButtonRef = ref(null)
const fillInTextareaRef = ref(null)
const returnToDeckButtonRef = ref(null)
const answerAudioPlayerRef = ref(null)
const questionAudioPlayerRef = ref(null)

const languages = ref([])
const showWavesModal = ref(false)

const currentFlashcardTag = computed(() => {
  const id = currentCard.value?.flashcard?.id
  if (!id) return ''
  return `#[${id}]`
})

const currentFlashcardId = computed(() => {
  const id = currentCard.value?.flashcard?.id
  return id ? String(id) : ''
})

const isFillInMode = computed(() => {
  const dir =
    currentCard.value?.flashcard?.presented_type || currentCard.value?.flashcard?.direction
  return dir && dir.toLowerCase().includes('fillin')
})

const isWordbankMode = computed(() => {
  const dir =
    currentCard.value?.flashcard?.presented_type || currentCard.value?.flashcard?.direction
  return dir && dir.toLowerCase().includes('wordbank')
})

const isFillInLikeMode = computed(() => isFillInMode.value || isWordbankMode.value)

const isJustInformationMode = computed(() => {
  const dir =
    currentCard.value?.flashcard?.presented_type || currentCard.value?.flashcard?.direction
  return dir && dir.toLowerCase() === 'justinformation'
})

/** Multiple-choice quiz: select one of the options (text or image). */
const isQuizMode = computed(() => {
  const dir =
    currentCard.value?.flashcard?.presented_type || currentCard.value?.flashcard?.direction
  return dir && dir.toLowerCase().startsWith('quiz')
})

const wordbankChips = ref<WordbankChip[]>([])
const wordbankSelectedIds = ref<string[]>([])
/** Server target: selected chip texts joined in order must equal this. */
const wordbankExpectedNormalized = ref('')

/** Ordered chip texts for server-side token grading (word-bank modes only). */
function wordbankAnswerTokens(): string[] | undefined {
  if (!isWordbankMode.value) return undefined
  const byId = new Map(wordbankChips.value.map((c) => [c.id, c]))
  return wordbankSelectedIds.value.map((id) => byId.get(id)?.text).filter((t): t is string => !!t)
}

function syncUserAnswerFromWordbank() {
  if (!isWordbankMode.value) return
  const byId = new Map(wordbankChips.value.map((c) => [c.id, c]))
  userAnswer.value = wordbankSelectedIds.value
    .map((id) => byId.get(id)?.text)
    .filter(Boolean)
    .join(' ')
}

function pickWordbankChip(id: string) {
  if (fillinResult.value || wordbankSelectedIds.value.includes(id)) return
  wordbankSelectedIds.value = [...wordbankSelectedIds.value, id]
  syncUserAnswerFromWordbank()
}

function unpickWordbankChip(id: string) {
  if (fillinResult.value) return
  wordbankSelectedIds.value = wordbankSelectedIds.value.filter((x) => x !== id)
  syncUserAnswerFromWordbank()
}

function rebuildWordbankForCard() {
  wordbankSelectedIds.value = []
  wordbankChips.value = []
  wordbankExpectedNormalized.value = ''
  userAnswer.value = ''
  const card = currentCard.value
  if (!card || !isWordbankMode.value) return
  const fc = card.flashcard || {}
  wordbankChips.value = (fc.wordbank_chips as WordbankChip[] | undefined) ?? []
  wordbankExpectedNormalized.value = fc.wordbank_expected_normalized ?? ''
}

const showCanonicalForm = computed(() => {
  const fc = currentCard.value?.flashcard
  if (!fc?.canonical_form) return false
  const main = (fc.word ?? fc.free_content_front ?? '').trim().toLowerCase()
  const canonical = fc.canonical_form.trim().toLowerCase()
  return main !== canonical
})

/**
 * True when fill-in / wordbank answer was correct.
 * Prefer `answer_correct`. Do not treat ReviewResponse.`success` as correctness (always true on 200).
 */
const isFillinCorrect = computed(() => {
  const r = fillinResult.value
  if (!r) return false
  if (r.answer_correct !== undefined && r.answer_correct !== null) return r.answer_correct === true
  return r.correct === true
})

const getLanguageName = (langId: number) => {
  const lang = languages.value.find((l) => l.id === langId)
  return lang?.real_name || t('flashcardStudy.unknownLanguage')
}

/** Anonymous fill-in / wordbank: check if user answer matches expected. */
function isAnonFillinAnswerCorrect() {
  const card = currentCard.value
  const side = card?.progress?.[0]?.card_side
  const fc = card?.flashcard
  if (!fc || !side) return false
  const expectedRaw = expectedFillinLikeAnswer(fc, side)
  if (!expectedRaw) return false
  const userRaw = userAnswer.value.trim()
  if (!userRaw) return false
  // Chips are already normalized; correct iff selection order matches expected_normalized.
  if (isWordbankMode.value) {
    const expected = wordbankExpectedNormalized.value
    return expected.length > 0 && userRaw === expected
  }
  const user = userRaw.toLowerCase()
  const expectedLower = expectedRaw.toLowerCase()
  if (expectedLower.includes(';')) {
    const options = expectedLower
      .split(';')
      .map((s) => s.trim())
      .filter(Boolean)
    return options.some((opt) => opt === user)
  }
  return expectedLower === user
}

const loadDueCards = async (singleCardId: number | null = null) => {
  isLoading.value = true
  try {
    let response
    if (singleCardId) {
      // Fetch a single specific card for review
      response = await getFlashcards({
        collection_id: collectionIdParam.value,
        flashcard_id: singleCardId,
        per_page: 1, // Ensure we only get one
      })
      // Adapt the response structure if necessary, assuming it returns a list
      remainingCards.value = response.data.flashcards
      singleCardSession.value = true
      totalCards.value = 1 // Only one card in this session
    } else {
      // Fetch all due cards
      response = await getDueCards({
        collection_id: collectionIdParam.value,
        level_id: levelIdParam.value || undefined,
        ...(isCappedSession.value ? { per_page: STUDY_SESSION_MAX_CARDS } : {}),
      })
      if (isCappedSession.value) {
        // Never queue more than the session has room for; the total is capped too.
        const room = studySessionRoom(cardsShown.value)
        remainingCards.value = (response.data.flashcards || []).slice(0, room)
        totalCards.value = Math.min(
          STUDY_SESSION_MAX_CARDS,
          cardsShown.value + Number(response.data.total || 0)
        )
      } else {
        remainingCards.value = response.data.flashcards
        totalCards.value = response.data.total
      }
    }
    loadNextCard()
  } catch {
    loadFailed.value = true
  } finally {
    isLoading.value = false
  }
}

/** Anonymous level mode: load all cards for the level (no auth), shape as study cards. */
const loadLevelCardsForAnon = async () => {
  const lid = levelIdParam.value
  const cid = collectionIdParam.value
  if (!lid || !cid) return
  isLoading.value = true
  try {
    const levelsRes = await getLevels(cid)
    const list = levelsRes.data.levels || []
    const level = list.find((l) => l.level_id === lid)
    if (level && !isLevelUnlockedForAnon(cid, level)) {
      const activeId = resolveAndRememberActiveLevelId(cid, list)
      router.replace(
        activeId != null
          ? `/collections/${cid}/lingo/levels?focusLevelId=${activeId}`
          : `/collections/${cid}/lingo/levels`
      )
      return
    }
    if (level) {
      anonLevelMeta.value = { min_cards: level.min_cards, min_success_rate: level.min_success_rate }
      setActiveLevelId(cid, Number(lid))
    }
    const all = []
    let page = 1
    const perPage = 100
    let total = 0
    do {
      const res = await getLevelCards(lid, page, perPage)
      const list = res.data.cards || []
      total = res.data.total || 0
      for (const c of list) {
        all.push({
          flashcard: {
            id: c.flashcard_id,
            word: c.word,
            definition: c.definition,
            free_content_front: c.free_content_front,
            free_content_back: c.free_content_back,
            has_front_image: c.has_front_image,
            has_back_image: c.has_back_image,
            sound_url: c.sound_url,
            collection_id: c.collection_id,
            item_id: c.item_id,
            direction: 'direct',
          },
          progress: [{ card_side: 'direct', status: 'new' }],
        })
      }
      page++
    } while (all.length < total)
    remainingCards.value = all
    totalCards.value = all.length
    loadNextCard()
  } catch {
    loadFailed.value = true
  } finally {
    isLoading.value = false
  }
}

/** Anonymous no-levels mode: load all flashcards for the collection (public API), one study card per side. Returns true if cards were loaded. */
const loadCollectionCardsForAnon = async () => {
  const cid = collectionIdParam.value
  if (!cid) return false
  isLoading.value = true
  try {
    const res = await getCollectionFlashcardsPublic(cid)
    const list = res.data.flashcards || []
    const all = []
    for (const item of list) {
      const progressList = item.progress || []
      for (const p of progressList) {
        all.push({
          flashcard: item.flashcard,
          progress: [{ ...p, status: p.status || 'new' }],
        })
      }
    }
    if (all.length === 0) return false
    remainingCards.value = all
    totalCards.value = all.length
    isAnonNoLevelsMode.value = true
    anonLevelMeta.value = null
    loadNextCard()
    return true
  } finally {
    isLoading.value = false
  }
}

function normalizeAnonLevelProgress(p: ReturnType<typeof getProgress>): LevelProgressData {
  if (p && typeof p === 'object' && 'total_answers' in p) {
    return p as LevelProgressData
  }
  return { cards_completed: 0, correct_answers: 0, total_answers: 0 }
}

const applyAnonLevelProgress = (correct: boolean) => {
  const cid = collectionIdParam.value
  const lid = isAnonNoLevelsMode.value ? 0 : levelIdParam.value
  if (!cid || lid == null) return
  const cur = normalizeAnonLevelProgress(getProgress(cid, lid))
  const total_answers = (cur.total_answers || 0) + 1
  const correct_answers = (cur.correct_answers || 0) + (correct ? 1 : 0)
  const cards_completed = correct_answers
  let completed_at = cur.completed_at ?? null
  const meta = anonLevelMeta.value
  if (meta && total_answers > 0) {
    const rate = correct_answers / total_answers
    if (cards_completed >= meta.min_cards && rate >= meta.min_success_rate) {
      completed_at = new Date().toISOString()
    }
  }
  saveLevelProgress(cid, lid, { cards_completed, correct_answers, total_answers, completed_at })
}

const loadNextCard = () => {
  if (isCappedSession.value && cardsShown.value >= STUDY_SESSION_MAX_CARDS) {
    // Session cap reached: end normally (summary screen), even if more cards are due.
    remainingCards.value = []
    currentCard.value = null
    sessionCapReached.value = true
    return
  }
  if (remainingCards.value.length > 0) {
    currentCard.value = remainingCards.value.shift()
    if (isCappedSession.value) cardsShown.value += 1
    showAnswer.value = false
    userAnswer.value = ''
    fillinResult.value = null
    quizResult.value = null
    wordbankSelectedIds.value = []
    wordbankChips.value = []
    wordbankExpectedNormalized.value = ''
  } else {
    currentCard.value = null
  }
}

const userAnswer = ref('')
const isSubmitting = ref(false)
const fillinResult = ref(null)
const quizResult = ref(null)
/** Save the previewed grade when the learner advances or ends the session. */
const pendingGradeCommit = ref(null)
const showInlineAction = computed(() => isJustInformationMode.value || !!pendingGradeCommit.value)
const gradeCorrect = computed(() => quizResult.value?.correct === true || isFillinCorrect.value)

/** Image quiz: options are "item_id:side"; build list with image URLs for current collection. */
const quizImageOptions = computed(() => {
  const fc = currentCard.value?.flashcard
  const opts = fc?.quiz_options
  if (!opts?.length || !fc?.collection_id) return null
  const first = opts[0]
  if (typeof first !== 'string' || !first.includes(':')) return null
  return opts.map((id) => ({
    id,
    imageUrl: `/api/collections/${fc.collection_id}/items/${id.split(':')[0]}/image/${id.split(':')[1] || 'front'}`,
  }))
})

function recordAnswer() {
  cardsAnsweredInSession.value += 1
  try {
    sessionStorage.setItem(ANON_BANNER_ANSWERED_KEY, String(cardsAnsweredInSession.value))
  } catch {}
}

const submitAnswer = async (rating?: number) => {
  if (pendingGradeCommit.value || (isFillInLikeMode.value && !userAnswer.value.trim())) return
  if (!currentCard.value || isSubmitting.value) return
  actionFailed.value = false
  isSubmitting.value = true

  try {
    if (isAnonLevelMode.value || isAnonNoLevelsMode.value) {
      let correct
      if (isFillInLikeMode.value) {
        if (isWordbankMode.value) syncUserAnswerFromWordbank()
        correct = isAnonFillinAnswerCorrect()
        fillinResult.value = { correct, message: correct ? t('flashcardStudy.correctAnswer') : '' }
        pendingGradeCommit.value = {
          kind: 'fillin',
          answer: userAnswer.value.trim(),
          correct,
        }
        await nextTick()
        if (!isJustInformationMode.value) answerAudioPlayerRef.value?.play()
      } else {
        correct = typeof rating === 'number' ? rating >= 3 : true
        applyAnonLevelProgress(correct)
        recordAnswer()
        loadNextCard()
      }
      isSubmitting.value = false
      return
    }
    if (isFillInLikeMode.value) {
      if (isWordbankMode.value) syncUserAnswerFromWordbank()
      const answer = userAnswer.value.trim()
      const answerTokens = wordbankAnswerTokens()
      const response = await submitFillinAnswer({
        flashcard_id: currentCard.value.flashcard.id,
        card_side: currentCard.value.progress[0].card_side,
        presented_type: currentCard.value.flashcard.presented_type,
        answer,
        answer_tokens: answerTokens,
      })
      fillinResult.value = response.data
      pendingGradeCommit.value = {
        kind: 'fillin',
        answer,
        answerTokens,
        correct: isFillinCorrect.value,
      }
      await nextTick()
      if (!isJustInformationMode.value) answerAudioPlayerRef.value?.play()
    } else if (!isQuizMode.value) {
      await reviewFlashcard({
        flashcard_id: currentCard.value.flashcard.id,
        rating,
        card_side: currentCard.value.progress[0].card_side,
        presented_type: currentCard.value.flashcard.presented_type,
      })
      recordAnswer()
      loadNextCard()
      await checkForDueChanges()
    }
    // Quiz mode is handled by submitQuizOption
  } catch {
    actionFailed.value = true
  } finally {
    isSubmitting.value = false
  }
}

const submitQuizOption = async (selectedOption) => {
  if (!currentCard.value || isSubmitting.value) return
  const fc = currentCard.value.flashcard
  const options = quizImageOptions.value?.length
    ? quizImageOptions.value.map((o) => o.id)
    : fc.quiz_options || []
  actionFailed.value = false
  isSubmitting.value = true
  try {
    if (isAnonLevelMode.value || isAnonNoLevelsMode.value) {
      const correct =
        String(selectedOption).trim().toLowerCase() ===
        String((fc.quiz_options || [])[0] || '')
          .trim()
          .toLowerCase()
      quizResult.value = { correct, message: correct ? '' : t('flashcardStudy.correctAnswer') }
      pendingGradeCommit.value = {
        kind: 'quiz',
        selectedOption,
        options,
        correct,
      }
    } else {
      const response = await submitQuizAnswer({
        flashcard_id: fc.id,
        card_side: currentCard.value.progress[0].card_side,
        presented_type: currentCard.value.flashcard.presented_type,
        selected_answer_text: selectedOption,
        presented_options: options,
      })
      quizResult.value = response.data
      pendingGradeCommit.value = {
        kind: 'quiz',
        selectedOption,
        options,
        correct: response.data?.correct === true,
      }
    }
    await nextTick()
    if (quizResult.value?.correct && fc.sound_url) answerAudioPlayerRef.value?.play()
  } catch {
    actionFailed.value = true
  } finally {
    isSubmitting.value = false
  }
}

async function commitPendingGrade(rating: number) {
  const pending = pendingGradeCommit.value
  if (!pending || !currentCard.value) return
  if (isAnonLevelMode.value || isAnonNoLevelsMode.value) {
    applyAnonLevelProgress(rating >= 3)
    pendingGradeCommit.value = null
    return
  }
  if (pending.kind === 'fillin') {
    await submitFillinAnswer({
      flashcard_id: currentCard.value.flashcard.id,
      card_side: currentCard.value.progress[0].card_side,
      presented_type: currentCard.value.flashcard.presented_type,
      answer: pending.answer,
      answer_tokens: pending.answerTokens,
      rating,
    })
  } else if (pending.kind === 'quiz') {
    await submitQuizAnswer({
      flashcard_id: currentCard.value.flashcard.id,
      card_side: currentCard.value.progress[0].card_side,
      presented_type: currentCard.value.flashcard.presented_type,
      selected_answer_text: pending.selectedOption,
      presented_options: pending.options,
      rating,
    })
  }
  pendingGradeCommit.value = null
}

function endSession() {
  if (pendingGradeCommit.value) return advanceGradedCard(true)
  return router.push(returnToUrl.value)
}

async function advanceGradedCard(exit = false) {
  if (isSubmitting.value || !pendingGradeCommit.value || !currentCard.value) return
  actionFailed.value = false
  isSubmitting.value = true
  try {
    await commitPendingGrade(pendingGradeCommit.value.correct ? 3 : 1)
    recordAnswer()
    if (exit) {
      await router.push(returnToUrl.value)
      return
    }
    loadNextCard()
    if (!isAnonLevelMode.value && !isAnonNoLevelsMode.value) await checkForDueChanges()
  } catch {
    actionFailed.value = true
  } finally {
    isSubmitting.value = false
  }
}

const snoozeCard = async () => {
  if (!currentCard.value || isSubmitting.value) return
  actionFailed.value = false
  isSubmitting.value = true
  try {
    if (isAnonLevelMode.value || isAnonNoLevelsMode.value) {
      loadNextCard()
      return
    }
    await snoozeFlashcard(currentCard.value.flashcard.id)
    loadNextCard()
    await checkForDueChanges()
  } catch {
    actionFailed.value = true
  } finally {
    isSubmitting.value = false
  }
}

const revealAnswerAndPlayAudio = async () => {
  showAnswer.value = true
  showNewCardsMessage.value = false
  if (!isJustInformationMode.value) {
    // Don't play audio for justinformation cards on reveal
    await nextTick() // Wait for the answer section to render
    answerAudioPlayerRef.value?.play() // Play audio when answer is revealed
  }
}

const openWavesModal = () => {
  if (!currentCard.value) return
  showWavesModal.value = true
}

watch(currentCard, () => {
  if (showWavesModal.value) {
    showWavesModal.value = false
  }
})

const newCardsMessage = ref('')
const showNewCardsMessage = ref(false)

async function checkForDueChanges() {
  if (
    currentCard.value ||
    remainingCards.value.length ||
    singleCardSession.value ||
    sessionCapReached.value
  )
    return
  await loadDueCards()
  if (currentCard.value) {
    showNewCardsMessage.value = true
    newCardsMessage.value = t('flashcardStudy.newCardsMessage')
  }
}

// --- Focus and Keyboard Handling ---

// Watch for changes in the current card: rebuild wordbank, auto-play
watch(
  currentCard,
  (newCard) => {
    studyPage.value?.scrollTo({ top: 0 })
    rebuildWordbankForCard()
    // Auto-play question audio when showing a direct card with sound (play runs after nextTick; AudioPlayer loads then plays)
    if (newCard?.progress?.[0]?.card_side === 'direct' && newCard?.flashcard?.sound_url) {
      nextTick(() => {
        questionAudioPlayerRef.value?.play()
      })
    }
  },
  { immediate: true }
)

watch(
  [currentCard, isLoading, fillinResult, quizResult, showAnswer, isSubmitting],
  () => {
    if (isLoading.value || loadFailed.value || isSubmitting.value) return
    if (!currentCard.value) returnToDeckButtonRef.value?.$el.focus()
    else if (pendingGradeCommit.value) nextCardButtonRef.value?.$el.focus()
    else if (isFillInMode.value) fillInTextareaRef.value?.focus()
    else if (!showAnswer.value) showAnswerButtonRef.value?.$el.focus()
  },
  { flush: 'post' }
)

const handleKeydown = (event) => {
  // Let navigation links and controls handle their own Enter and Space keys.
  if (
    event.defaultPrevented ||
    showWavesModal.value ||
    isLoading.value ||
    loadFailed.value ||
    isSubmitting.value ||
    event.target?.closest?.('header, nav, dialog, button, a')
  )
    return
  // Ignore keys typed into inputs, textareas and rich editors (comment modal, etc.)
  if (isTypingInEditable(event)) {
    return
  }

  if (event.key === ' ' || event.key === 'Enter') {
    event.preventDefault() // Prevent default space/enter behavior

    if (pendingGradeCommit.value) void advanceGradedCard()
    else if (!currentCard.value) void router.push(returnToUrl.value)
    else if (isJustInformationMode.value) void submitAnswer(4)
    else if (isFillInLikeMode.value && userAnswer.value.trim()) void submitAnswer()
    else if (!isQuizMode.value && !isFillInLikeMode.value && !showAnswer.value)
      void revealAnswerAndPlayAudio()
  } else if (showAnswer.value && !isFillInLikeMode.value) {
    // Handle rating button shortcuts
    if (event.key === '1') {
      submitAnswer(1) // Forgot
    } else if (event.key === '2') {
      submitAnswer(3) // Good
    } else if (event.key === '3') {
      submitAnswer(4) // Easy
    }
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeydown)
})

// --- End Focus and Keyboard Handling ---

const getStatusClass = (status: string) => {
  const classes = {
    new: 'text-blue-600 bg-blue-50 px-2 py-1 rounded-full text-xs',
    learning: 'text-yellow-600 bg-yellow-50 px-2 py-1 rounded-full text-xs',
    review: 'text-green-600 bg-green-50 px-2 py-1 rounded-full text-xs',
    graduated: 'text-purple-600 bg-purple-50 px-2 py-1 rounded-full text-xs',
  }
  return classes[status.toLowerCase()] || ''
}

useSeoHead({ title: () => t('flashcardStudy.title') })

async function startStudy() {
  loadFailed.value = false
  isLoading.value = true
  try {
    const stored = sessionStorage.getItem(ANON_BANNER_ANSWERED_KEY)
    cardsAnsweredInSession.value = parseInt(stored || '0', 10)
  } catch (_) {}
  try {
    const langsResponse = await getLanguages()
    languages.value = langsResponse.data

    await fetchCollectionMeta()

    if (isAnonLevelMode.value) {
      await loadLevelCardsForAnon()
      return
    }
    if (!auth.state.isLoggedIn) {
      const cid = collectionIdParam.value
      const loaded = await loadCollectionCardsForAnon()
      if (!loaded) {
        router.replace(`/collections/${cid}/lingo/levels`)
      }
      return
    }
    const cardIdStr = queryStr(route.query.card_id)
    const cardIdToLoad = cardIdStr ? parseInt(cardIdStr, 10) : null
    await loadDueCards(cardIdToLoad)
  } catch {
    loadFailed.value = true
    isLoading.value = false
  }
}

onMounted(startStudy)
</script>

<style scoped>
.study-session-layout {
  display: flex;
  flex-direction: column;
  flex: 1 0 auto;
}

.study-session-scroll-area {
  flex: 1 0 auto;
  min-width: 0;
  overflow-wrap: anywhere;
}

.study-card-panel {
  border-color: #d1d5db;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.55);
}

.study-controls-dock {
  flex-shrink: 0;
  position: sticky;
  bottom: 0;
  z-index: 10;
  padding-top: 0.5rem;
  box-sizing: border-box;
}

.study-controls-surface {
  width: min(100%, 42rem);
  margin-inline: auto;
  border-color: #93c5fd;
  border-bottom-width: 0;
  border-bottom-left-radius: 0;
  border-bottom-right-radius: 0;
  box-shadow:
    0 0 0 1px rgba(147, 197, 253, 0.5),
    0 10px 22px -14px rgba(30, 64, 175, 0.45);
}
</style>
