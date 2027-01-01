<template>
  <div class="feed-page">
    <FeedPageBody>
      <CollectionPageHeader
        :loading="!collection"
        :collection="collection"
        :cover-image-url="collectionCoverDisplayUrl"
        :cover-image-alt="
          collection ? t('collectionDetail.coverImageAlt', { name: collection.name }) : ''
        "
        :cover-lightbox-dialog-label="
          collection ? t('collectionDetail.coverLightboxDialog', { name: collection.name }) : ''
        "
        :cover-lightbox-close-label="t('collectionDetail.coverLightboxClose')"
        :public-label="t('collectionDetail.public')"
        :private-label="t('collectionDetail.private')"
        :created-by-label="t('collectionDetail.createdBy')"
        :items-count-label="
          t('collectionDetail.itemsCount', { count: collection?.item_count ?? 0 })
        "
      >
        <template #hint>
          <div class="flex items-center gap-2 text-gray-500 italic text-sm mb-1">
            <GalleryHorizontalEnd class="w-5 h-5 shrink-0" aria-hidden="true" />
            <span>{{ t('components.flashcardCollectionView.pageHint') }}</span>
          </div>
        </template>
        <template #title>
          {{ t('components.flashcardCollectionView.title', { collectionName: collection?.name }) }}
        </template>
        <template #meta-actions>
          <CollectionActionsMenu
            :collection-id="props.collectionId"
            :collection="collection"
            :is-owner="isOwner"
            @updated="onCollectionMenuUpdated"
            @refresh="loadFlashcards"
          />
        </template>
        <template #toolbar>
          <div class="flex flex-wrap items-center justify-center gap-2">
            <IconButton
              tag="router-link"
              :to="`/collections/${props.collectionId}`"
              :label="t('components.flashcardCollectionView.collectionButton')"
              button-classes="ui-btn--neutral-muted min-h-10 flex-auto sm:flex-none"
            >
              <template #icon> <List class="w-4 h-4 shrink-0" aria-hidden="true" /> </template>
            </IconButton>
            <IconButton
              v-if="(collection?.item_count ?? 0) > 0"
              tag="router-link"
              :to="`/collections/${props.collectionId}/tiktoknu`"
              :label="t('components.flashcardCollectionView.viewAsTiktoknu')"
              button-classes="ui-btn--accent-purple min-h-10 flex-auto sm:flex-none"
            >
              <template #icon>
                <GalleryVerticalIcon class="w-4 h-4 shrink-0" aria-hidden="true" />
              </template>
            </IconButton>
            <div
              v-if="isOwner && collection && collection.item_count > existingFlashcardIds.size"
              class="btn-group-forced flex flex-wrap items-center md:gap-y-2"
              role="group"
            >
              <IconButton
                tag="router-link"
                :to="`/collections/${collection.collection_id}?mode=add_flashcard`"
                :label="t('components.flashcardCollectionView.addFlashcardButton')"
                button-classes="ui-btn--create ui-btn--group-item md:flex-none"
              >
                <template #icon>
                  <PlusCircle class="w-4 h-4 shrink-0" aria-hidden="true" />
                </template>
              </IconButton>
              <IconButton
                :label="
                  isImporting
                    ? t('components.flashcardCollectionView.importing')
                    : t('components.flashcardCollectionView.importAllButton')
                "
                button-classes="ui-btn--delete ui-btn--group-item md:flex-none"
                :disabled="isImporting"
                @click="handleImport"
              >
                <template #icon>
                  <ImportIcon class="w-4 h-4 shrink-0" aria-hidden="true" />
                </template>
              </IconButton>
            </div>
            <IconButton
              v-if="isAnonView"
              tag="router-link"
              :to="`/collections/${props.collectionId}/lingo/levels`"
              :label="t('anonymousProgress.studyLevels')"
              button-classes="ui-btn--create min-h-10 w-full sm:w-auto"
            >
              <template #icon>
                <Repeat1 class="w-4 h-4 shrink-0" aria-hidden="true" />
              </template>
            </IconButton>
          </div>
          <div
            v-if="auth.state.isLoggedIn && collection"
            class="flex flex-row justify-center items-center gap-2 mt-4"
          >
            <IconButton
              tag="router-link"
              size="lg"
              :to="`/collections/${props.collectionId}/flashcards/study`"
              :label="
                t('flashcardCollection.studyNow', {
                  count: Math.min(dueCount, STUDY_SESSION_MAX_CARDS),
                })
              "
              button-classes="ui-btn--warning-orange"
            >
              <template #icon> <Repeat1 class="w-4 h-4 shrink-0" aria-hidden="true" /> </template>
            </IconButton>
          </div>
        </template>
      </CollectionPageHeader>
      <PageSkeleton v-if="!collection && isLoading" class="min-h-screen" :rows="5" />
      <div v-show="collection || !isLoading" class="flex flex-col gap-4">
        <!-- Anonymous: sign-in prompt -->
        <div
          v-if="isAnonView"
          class="bg-amber-50 border border-amber-200 rounded-lg p-4 text-center"
        >
          <p class="text-gray-700 mb-3">{{ t('anonymousProgress.signInToSaveProgress') }}</p>

          <p class="text-sm text-gray-600">{{ t('anonymousProgress.studyByLevelHint') }}</p>
        </div>
        <!-- Stats Overview -->
        <div v-if="!isAnonView" class="grid grid-cols-2 sm:grid-cols-4 gap-3">
          <StatCard
            v-for="(tone, status) in statusTones"
            :key="status"
            :tone="tone"
            :label="statusLabels[status]"
            :value="stats[status]"
          />
        </div>
        <!-- Filters -->
        <div v-if="!isAnonView" class="bg-white p-4 rounded-lg border shadow-sm">
          <div class="flex flex-wrap items-center gap-3">
            <ToolbarSelectDropdown :aria-label="statusLabels[filters.status]">
              <template #label>{{ statusLabels[filters.status] }}</template>
              <ToolbarSelectDropdownItem
                v-for="(label, status) in statusLabels"
                :key="status"
                :aria-pressed="filters.status === status"
                @click="filters.status = status"
              >
                {{ label }}
              </ToolbarSelectDropdownItem>
            </ToolbarSelectDropdown>
            <Button
              variant="toolbar"
              :aria-pressed="filters.onlyDue"
              @click="filters.onlyDue = !filters.onlyDue"
            >
              <template #icon>
                <component
                  :is="filters.onlyDue ? SquareCheck : Square"
                  class="ui-check-indicator size-4 shrink-0"
                  aria-hidden="true"
                />
              </template>
              {{ t('components.flashcardCollectionView.filters.dueCardsOnly') }}
            </Button>
          </div>
        </div>
        <!-- Flashcard List -->
        <div
          v-if="isAnonView"
          class="text-center py-4 bg-gray-50 rounded-lg border border-blue-100"
        >
          <p class="text-gray-600">{{ t('anonymousProgress.useLevelsToStudy') }}</p>
        </div>
        <PageSkeleton v-if="isLoading" :rows="5" />
        <!-- Keep the owner's Learn/Edit switch available before the first card is added. -->
        <template v-else-if="flashcards.length || (isOwner && isCourseMode)">
          <p v-if="!isCourseMode" class="text-xs text-gray-500">
            {{ t('courseOrder.filteredNote') }}
          </p>
          <CourseOrderedList
            :collection-id="props.collectionId"
            :is-owner="isOwner"
            :items="flashcards"
            :item-key="(c) => c.flashcard.item_id"
            :flashcard-id-of="(c) => c.flashcard.id"
            :flashcard-position-of="(item) => Number(item.flashcard?.position)"
            :flat="!isCourseMode"
            :focus-item-key="requestedItemId"
            :focus-level-id="focusLevelId"
            @changed="loadItemLevels"
          >
            <template #edit-tools>
              <LevelsPanel
                :collection-id="props.collectionId"
                :is-owner="isOwner"
                @changed="loadItemLevels"
              />
            </template>
            <template #item="{ item: card, eager }">
              <div
                :data-item-id="card.flashcard.item_id"
                :class="{
                  'cursor-pointer': isOwner,
                  'flashcard-item--highlight': highlightItemId === card.flashcard.item_id,
                }"
                class="surface-flashcard-summary"
                @click="onSummaryClick($event, card)"
              >
                <!-- Header: title · audio · actions (one row, wraps on narrow screens) -->
                <div class="flex items-center gap-2">
                  <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-1">
                    <div
                      role="heading"
                      aria-level="3"
                      class="min-w-0 break-words text-base font-medium leading-snug text-gray-800"
                    >
                      <template v-if="card.flashcard.word != null">{{
                        card.flashcard.word
                      }}</template>
                      <DefinitionContent
                        v-else
                        :eager="eager"
                        :content="card.flashcard.free_content_front ?? ''"
                      />
                    </div>
                    <ItemLevelBadges
                      v-if="!isCourseMode"
                      :levels="levelsForItem(card.flashcard.item_id)"
                      :collection-id="props.collectionId"
                    />
                    <span
                      v-if="card.flashcard.sound_url"
                      class="flex shrink-0 items-center"
                      @click.stop
                    >
                      <AudioPlayer
                        :url="card.flashcard.sound_url"
                        :collection-id="
                          card.flashcard.sound_url?.startsWith?.('/api/')
                            ? card.flashcard.collection_id
                            : undefined
                        "
                        :item-id="
                          card.flashcard.sound_url?.startsWith?.('/api/')
                            ? card.flashcard.item_id
                            : undefined
                        "
                        class="shrink-0"
                      />
                    </span>
                  </div>
                  <div class="flashcard-actions flex shrink-0 items-center gap-1">
                    <!-- Review now: a learning action, Learn mode only. -->
                    <IconButton
                      v-if="!isEditMode"
                      :aria-label="t('components.flashcardCollectionView.reviewNowAction')"
                      :title="t('components.flashcardCollectionView.reviewNowAction')"
                      :button-classes="'ui-btn--empty text-orange-600 hover:bg-orange-50'"
                      @click.stop="reviewSingleCard(card.flashcard.id)"
                    >
                      <template #icon> <Repeat1 class="h-4 w-4" /> </template>
                    </IconButton>
                    <IconButton
                      v-if="isOwner"
                      :aria-label="t('components.flashcardCollectionView.editAction')"
                      :title="t('components.flashcardCollectionView.editAction')"
                      button-classes="ui-btn--empty hover:bg-gray-100"
                      data-testid="flashcard-edit"
                      @click.stop="openFlashcard(card)"
                    >
                      <template #icon> <Pencil class="h-4 w-4" /> </template>
                    </IconButton>
                    <IconButton
                      v-if="!isCourseMode && isOwner"
                      :disabled="flashcards.indexOf(card) === 0 || isReordering"
                      :aria-label="t('components.flashcardCollectionView.moveUpAction')"
                      :button-classes="`ui-btn--empty ${flashcards.indexOf(card) === 0 || isReordering ? 'opacity-50 cursor-not-allowed' : 'hover:bg-gray-100'}`"
                      @click.stop="moveCard(card, 'up')"
                    >
                      <template #icon> <ArrowUp class="h-4 w-4" /> </template>
                    </IconButton>
                    <IconButton
                      v-if="!isCourseMode && isOwner"
                      :disabled="flashcards.indexOf(card) === flashcards.length - 1 || isReordering"
                      :aria-label="t('components.flashcardCollectionView.moveDownAction')"
                      :button-classes="`ui-btn--empty ${flashcards.indexOf(card) === flashcards.length - 1 || isReordering ? 'opacity-50 cursor-not-allowed' : 'hover:bg-gray-100'}`"
                      @click.stop="moveCard(card, 'down')"
                    >
                      <template #icon> <ArrowDown class="h-4 w-4" /> </template>
                    </IconButton>
                  </div>
                </div>

                <div class="mt-1 w-full text-sm text-gray-600">
                  <DefinitionContent
                    :eager="eager"
                    :content="card.flashcard.definition ?? card.flashcard.free_content_back ?? ''"
                  />
                </div>

                <div
                  v-if="card.flashcard.has_front_image || card.flashcard.has_back_image"
                  class="mt-2 flex flex-wrap gap-2"
                >
                  <img
                    v-if="card.flashcard.has_front_image"
                    :src="`/api/collections/${card.flashcard.collection_id}/items/${card.flashcard.item_id}/image/front`"
                    class="max-h-32 rounded-lg object-contain bg-gray-100"
                    alt="Front image"
                  />
                  <img
                    v-if="card.flashcard.has_back_image"
                    :src="`/api/collections/${card.flashcard.collection_id}/items/${card.flashcard.item_id}/image/back`"
                    class="max-h-32 rounded-lg object-contain bg-gray-100"
                    alt="Back image"
                  />
                </div>

                <div v-if="card.flashcard.notes" class="mt-1 text-xs text-gray-500">
                  {{ t('components.definitionCard.notesLabel') }}
                  <DefinitionContent :eager="eager" :content="card.flashcard.notes" />
                </div>

                <div
                  v-if="showCanonicalForCard(card)"
                  class="mt-1.5 flex items-center gap-1.5 text-xs"
                >
                  <EqualApproximately
                    class="h-3.5 w-3.5 shrink-0 text-blue-400"
                    :aria-label="t('components.definitionCard.canonicalLabel')"
                  />
                  <span class="min-w-0 break-words font-mono text-gray-700">{{
                    card.flashcard.canonical_form
                  }}</span>
                </div>

                <!-- Progress: one compact line per side, Learn mode only. -->
                <div
                  v-if="!isEditMode && card.progress?.length"
                  class="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1"
                >
                  <div
                    v-for="progress in getOrderedProgress(card.progress)"
                    :key="progress.card_side"
                    class="flex min-w-0 items-center gap-1.5 text-xs"
                  >
                    <span class="font-medium text-gray-600">{{ progress.card_side }}</span>
                    <div class="flashcard-progress h-1.5 w-16 shrink-0 rounded-full bg-gray-200">
                      <div
                        class="h-full rounded-full transition-colors duration-300"
                        :class="getProgressBarClass(progress.status)"
                        :style="{ width: getProgressWidth(progress) }"
                      />
                    </div>
                    <span class="font-medium" :class="getStatusTextClass(progress.status)">{{
                      progress.status
                    }}</span>
                    <span v-if="progress.next_review_at" class="text-gray-500">
                      · {{ formatDate(progress.next_review_at) }}
                    </span>
                  </div>
                </div>
              </div>
            </template>
          </CourseOrderedList>
        </template>

        <div
          v-if="!isLoading && flashcards.length === 0"
          class="text-center py-12 bg-gray-50 rounded-lg border border-blue-100"
        >
          <p class="text-gray-600">{{ t('components.flashcardCollectionView.noFlashcards') }}</p>
        </div>

        <div v-if="!isCourseMode && totalPages > 1">
          <PaginationComponent
            :current-page="currentPage"
            :total-pages="totalPages"
            :total="flashcards.length"
            :per-page="perPage"
            @prev="handlePageChange(currentPage - 1)"
            @next="handlePageChange(currentPage + 1)"
          />
        </div>
      </div>
    </FeedPageBody>
    <div ref="paginationHost" class="contents" />
  </div>
</template>

<script setup lang="ts">
import PageSkeleton from '@/components/skeletons/PageSkeleton.vue'
import { useListMode } from '@/composables/useListMode'
import {
  ArrowUp,
  ArrowDown,
  Repeat1,
  EqualApproximately,
  GalleryHorizontalEnd,
  GalleryVerticalIcon,
  List,
  Pencil,
  PlusCircle,
  Square,
  SquareCheck,
} from '@lucide/vue'
import { ref, computed, onMounted, watch, nextTick } from 'vue'
import { useRouter, useRoute } from 'vue-router'

import {
  getFlashcards,
  getCollectionFlashcardsPublic,
  getLanguages,
  updateCardPosition,
  importFromCollection,
  getCollection,
  getCollectionImage,
} from '@/api'
import AudioPlayer from '@/components/AudioPlayer.vue'
import ItemLevelBadges from '@/components/ItemLevelBadges.vue'
import LevelsPanel from '@/components/levels/LevelsPanel.vue'
import { STUDY_SESSION_MAX_CARDS } from '@/config/studyConstants'
import CourseOrderedList from '@/components/levels/CourseOrderedList.vue'
import { useItemLevels } from '@/composables/useItemLevels'
import CollectionActionsMenu from '@/components/CollectionActionsMenu.vue'
import CollectionPageHeader from '@/components/CollectionPageHeader.vue'
import DefinitionContent from '@/components/DefinitionContent.vue'
import PaginationComponent from '@/components/PaginationComponent.vue'
import FeedPageBody from '@/components/layout/FeedPageBody.vue'
import { useFeedPaginationHost } from '@/composables/useFeedPaginationHost'
import {
  Button,
  IconButton,
  ImportIcon,
  StatCard,
  ToolbarSelectDropdown,
  ToolbarSelectDropdownItem,
} from '@packages/ui'
import { useAuth } from '@/composables/useAuth'
import { useSeoHead } from '@/composables/useSeoHead'
import { useI18n } from 'vue-i18n'
import { queryStr } from '@/utils/routeQuery'

const props = defineProps({
  collectionId: {
    type: [String, Number],
    required: true,
    validator: (value) => !isNaN(Number(value)),
  },
})

const auth = useAuth()
const route = useRoute()
const paginationHost = useFeedPaginationHost()
const isOwner = computed(() => {
  return auth.state.isLoggedIn && collection.value?.owner?.username === auth.state.username
})

function onCollectionMenuUpdated(next) {
  collection.value = next
}

// State
const flashcards = ref([])
const isLoading = ref(true)
const searchQuery = ref('')
const isImporting = ref(false)
const successMessage = ref('')

const existingFlashcardIds = ref(new Set())

const handleImport = async () => {
  if (isImporting.value) return

  isImporting.value = true
  try {
    const response = await importFromCollection({
      collection_id: parseInt(String(props.collectionId), 10),
    })

    successMessage.value = t('components.flashcardCollectionView.importSuccess', {
      importedCount: response.data.imported_count,
      skippedCount: response.data.skipped_count,
    })

    // Refresh flashcards list to show new cards
    await loadFlashcards()
    setTimeout(() => {
      successMessage.value = ''
    }, 3000)
  } catch (error) {
    console.error('Error importing collection:', error)
  } finally {
    isImporting.value = false
  }
}

const dueCount = ref(0)
const statusTones = {
  new: 'blue',
  learning: 'amber',
  review: 'green',
  graduated: 'purple',
} as const
const stats = ref({
  new: 0,
  learning: 0,
  review: 0,
  graduated: 0,
})

const statusLabels = computed(() => ({
  '': t('components.flashcardCollectionView.filters.allStatus'),
  new: t('components.flashcardCollectionView.stats.new'),
  learning: t('components.flashcardCollectionView.stats.learning'),
  review: t('components.flashcardCollectionView.stats.review'),
  graduated: t('components.flashcardCollectionView.stats.graduated'),
}))

const filters = ref({
  status: '' as keyof typeof statusLabels.value,
  onlyDue: false,
})

const currentPage = ref(parseInt(queryStr(route.query.page), 10) || 1)
const perPage = ref(10)
const totalPages = ref(1)

const handlePageChange = async (page) => {
  if (page === currentPage.value) return

  router.push({
    query: {
      ...route.query,
      page: page > 1 ? page : undefined,
    },
  })
  document.querySelector('.feed-page__body')?.scrollTo({ top: 0, behavior: 'instant' })
}

/** Course order (levels as headings) unless a status/due filter reorders the list. */
const isCourseMode = computed(() => !filters.value.status && !filters.value.onlyDue)
// Learn (progress, read-only order) vs Edit (owner: arrows/drag, progress hidden) — `?mode=edit`.
const { isEditMode: isEditModeRaw } = useListMode(() => isOwner.value)
const isEditMode = computed(() => isCourseMode.value && isEditModeRaw.value)
const focusLevelId = computed(() => {
  const m = /^#level-(\d+)$/.exec(route.hash || '')
  return m ? Number(m[1]) : null
})
const requestedItemId = computed(() => parseInt(queryStr(route.query.item), 10) || null)

/** Course mode lists every card: one bounded bulk request (public endpoint for guests). */
async function fetchAllFlashcards() {
  if (!auth.state.isLoggedIn) {
    const { data } = await getCollectionFlashcardsPublic(props.collectionId)
    return { flashcards: data.flashcards ?? [], total: data.flashcards?.length ?? 0, due_count: 0 }
  }
  const per = 5_000
  const first = await getFlashcards({ collection_id: props.collectionId, page: 1, per_page: per })
  const rest: (typeof first)[] = []
  for (let page = 2; (page - 1) * per < first.data.total; page++) {
    rest.push(await getFlashcards({ collection_id: props.collectionId, page, per_page: per }))
  }
  const all = [first, ...rest].flatMap((r) => r.data.flashcards)
  return { ...first.data, flashcards: all, total: all.length }
}

const loadFlashcards = async () => {
  isLoading.value = true
  try {
    const response = isCourseMode.value
      ? { data: await fetchAllFlashcards() }
      : await getFlashcards({
          collection_id: props.collectionId,
          status: filters.value.status || undefined,
          due: filters.value.onlyDue || undefined,
          page: currentPage.value,
          per_page: perPage.value,
        })

    flashcards.value = response.data.flashcards
    dueCount.value = response.data.due_count
    totalPages.value = isCourseMode.value ? 1 : Math.ceil(response.data.total / perPage.value)
    existingFlashcardIds.value = new Set(
      response.data.flashcards.map((f) => f.flashcard.definition_id)
    )
    updateStats()
  } catch (error) {
    console.error('Error loading flashcards:', error)
  } finally {
    isLoading.value = false
  }
}

// Update stats from flashcards data
const updateStats = () => {
  stats.value = {
    new: 0,
    learning: 0,
    review: 0,
    graduated: 0,
  }

  flashcards.value.forEach((card) => {
    stats.value[card.progress[0].status.toLowerCase()]++
  })
}

const showCanonicalForCard = (card) => {
  const fc = card?.flashcard
  if (!fc?.canonical_form) return false
  const main = (fc.word ?? fc.free_content_front ?? '').trim().toLowerCase()
  const canonical = fc.canonical_form.trim().toLowerCase()
  return main !== canonical
}

function onSummaryClick(event: MouseEvent, card) {
  if (!isOwner.value || (event.target instanceof Element && event.target.closest('a, button')))
    return
  openFlashcard(card)
}

const openFlashcard = (card) => {
  router.push({
    path: `/collections/${props.collectionId}`,
    query: {
      editItem: card.flashcard.item_id,
    },
  })
}

watch(
  filters,
  () => {
    currentPage.value = 1
    loadFlashcards()
  },
  { deep: true }
)

// Format helpers
const formatDate = (date) => {
  if (!date) return 'Not scheduled'
  return new Date(date).toLocaleDateString(locale.value, {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

const getProgressWidth = (progress) => {
  const progressMap = {
    new: '0%',
    learning: '33%',
    review: '66%',
    graduated: '100%',
  }
  return progressMap[progress.status] || '0%'
}

const getStatusTextClass = (status) => {
  const classes = {
    new: 'text-nav-link',
    learning: 'text-yellow-600',
    review: 'text-green-600',
    graduated: 'text-purple-600',
  }
  return classes[status] || 'text-gray-600'
}

const getProgressBarClass = (status) => {
  const classes = {
    new: 'bg-nav-link',
    learning: 'bg-yellow-500',
    review: 'bg-green-500',
    graduated: 'bg-purple-500',
  }
  return classes[status] || 'bg-gray-400'
}

const getOrderedProgress = (progressList = []) => {
  const sideOrder = {
    direct: 0,
    reverse: 1,
  }

  return [...progressList].sort((a, b) => {
    const left = sideOrder[a.card_side] ?? Number.MAX_SAFE_INTEGER
    const right = sideOrder[b.card_side] ?? Number.MAX_SAFE_INTEGER
    return left - right
  })
}

watch(searchQuery, () => {
  currentPage.value = 1 // Reset page when search changes
})

const languages = ref([])

const loadLanguages = async () => {
  try {
    const response = await getLanguages()
    languages.value = response.data
  } catch (error) {
    console.error('Error loading languages:', error)
  }
}

const collection = ref(null)

// Sync page from URL
const syncFromRoute = () => {
  currentPage.value = parseInt(queryStr(route.query.page), 10) || 1
}

watch(
  () => route.query.page,
  (newPage) => {
    const pageNum = parseInt(queryStr(newPage), 10) || 1
    if (pageNum !== currentPage.value) {
      syncFromRoute()
      loadFlashcards()
    }
  }
)

const { t, locale } = useI18n()
const pageTitle = ref(t('seo.publicTitles.FlashcardCollection'))
useSeoHead({ title: pageTitle })

const isAnonView = computed(() => !auth.state.isLoggedIn)

const collectionCoverDisplayUrl = computed(() => {
  if (!collection.value?.has_cover_image) return null
  return getCollectionImage(props.collectionId, { cached: true })
})

const { load: loadItemLevels, levelsForItem } = useItemLevels(() => props.collectionId)

/** `?item=<itemId>`: jump to the page holding that item, scroll to it and highlight it. */
const highlightItemId = ref<number | null>(null)

async function findItemPage(itemId: number): Promise<number | null> {
  const scanSize = 100
  for (let p = 1; p <= 50; p++) {
    const { data } = await getFlashcards({
      collection_id: props.collectionId,
      status: filters.value.status || undefined,
      due: filters.value.onlyDue || undefined,
      page: p,
      per_page: scanSize,
    })
    const idx = data.flashcards.findIndex((f) => f.flashcard.item_id === itemId)
    if (idx >= 0) return Math.floor(((p - 1) * scanSize + idx) / perPage.value) + 1
    if (p * scanSize >= data.total) return null
  }
  return null
}

async function focusRequestedItem() {
  const itemId = parseInt(queryStr(route.query.item), 10)
  if (!itemId) return
  highlightItemId.value = itemId
  if (!flashcards.value.some((f) => f.flashcard.item_id === itemId)) {
    try {
      const page = await findItemPage(itemId)
      if (page && page !== currentPage.value) {
        currentPage.value = page
        await router.replace({ query: { ...route.query, page: page > 1 ? page : undefined } })
        await loadFlashcards()
      }
    } catch (error) {
      console.error('Error locating item:', error)
    }
  }
  await nextTick()
  document
    .querySelector(`[data-item-id="${itemId}"]`)
    ?.scrollIntoView({ behavior: 'smooth', block: 'center' })
}

onMounted(async () => {
  syncFromRoute()
  loadItemLevels()
  try {
    const response = await getCollection(String(props.collectionId))
    collection.value = response.data
    pageTitle.value = collection.value.name
  } catch (error) {
    console.error('Error fetching collection:', error)
  }

  await Promise.all([loadFlashcards(), loadLanguages()])
  // Course mode focuses `?item=` itself (CourseOrderedList); flat mode pages to it.
  if (!isCourseMode.value) await focusRequestedItem()
})

const router = useRouter()

const isReordering = ref(false)

const moveCard = async (card, direction) => {
  if (isReordering.value) return

  isReordering.value = true
  const currentIndex = flashcards.value.findIndex((c) => c.flashcard.id === card.flashcard.id)
  const newIndex = direction === 'up' ? currentIndex - 1 : currentIndex + 1

  try {
    // Get current and target positions
    const currentPosition = card.flashcard.position
    const targetPosition = direction === 'up' ? currentPosition - 1 : currentPosition + 1

    // Update position on server
    await updateCardPosition(card.flashcard.id, targetPosition)

    // Optimistically update local state
    const cards = [...flashcards.value]
    const [movedCard] = cards.splice(currentIndex, 1)
    movedCard.flashcard.position = targetPosition
    cards.splice(newIndex, 0, movedCard)

    // Update flashcards with new order
    flashcards.value = cards.sort((a, b) => a.flashcard.position - b.flashcard.position)
  } catch (error) {
    console.error('Error reordering flashcard:', error)
    // Show error notification if needed
  } finally {
    isReordering.value = false
  }
}

const reviewSingleCard = (flashcardId) => {
  router.push(`/collections/${props.collectionId}/flashcards/study?card_id=${flashcardId}`)
}
</script>

<style scoped>
.surface-flashcard-summary :deep(ul) {
  @apply my-1 block list-disc;
}

.surface-flashcard-summary :deep(ol) {
  @apply my-1 block list-decimal;
}

.flashcard-item--highlight {
  box-shadow:
    0 0 0 2px #3b82f6,
    0 0 0 6px rgba(59, 130, 246, 0.2);
  animation: flashcard-item-pulse 1.6s ease-out 2;
}

@keyframes flashcard-item-pulse {
  0% {
    background-color: #dbeafe;
  }
  100% {
    background-color: transparent;
  }
}

.ui-btn--back,
.ui-btn--forward {
  @apply px-4 py-2 text-sm border rounded-md;
}

.ui-btn--back:disabled,
.ui-btn--forward:disabled {
  @apply opacity-50 cursor-not-allowed;
}

.ui-btn--back:not(:disabled),
.ui-btn--forward:not(:disabled) {
  @apply hover:bg-gray-50;
}

.progress-bar {
  transition: width 0.3s ease-in-out;
}
</style>
