<template>
  <LingoLayout fill>
    <template #topbar>
      <LingoCatalogControls v-model:segment="segment" v-model:sort-by="sortBy" />
    </template>
    <h1 class="sr-only">{{ catalogTitle }}</h1>
    <!-- Wait to reveal the grid until the first catalog payload and the auth state are both known:
         the aside (streak) depends on auth, so painting earlier shifts the grid (CLS). -->
    <PageSkeleton v-if="!isReady" layout="grid" :rows="6" class="p-4" />

    <LingoFeedLayout
      v-else
      desktop-header
      class="min-h-0 flex-1"
      :show-aside="displayedSegment === 'courses' && auth.state.isLoggedIn"
      :show-header-aside="false"
      :aria-busy="isLoading || undefined"
    >
      <template #header>
        <LingoCatalogControls v-model:segment="segment" v-model:sort-by="sortBy" />
      </template>

      <template #toolbar>
        <Input
          v-model="searchQuery"
          type="text"
          data-live-search
          class="input-field w-full sm:max-w-md"
          :placeholder="
            segment === 'courses'
              ? t('lingo.searchCourses')
              : t('collectionList.searchPlaceholderCollections')
          "
        />
      </template>

      <!-- Keep the previous grid until the next payload lands (brandbook §8.2). -->
      <!-- Adaptive: as many 240px+ columns as the main column fits (wider without the aside). -->
      <div class="lingo-course-grid">
        <LingoCourseCard
          v-for="collection in collections"
          :key="collection.collection_id"
          :collection="collection"
          :is-active="activeCourseId === collection.collection_id"
          :disabled="isSelecting"
          @select="onSelectCourse"
        />
      </div>
      <PaginationComponent
        v-if="totalPages > 1"
        :current-page="currentPage"
        :total-pages="totalPages"
        :total="totalCollections"
        :per-page="perPage"
        class="mt-6 w-full"
        @prev="prevPage"
        @next="nextPage"
      />
      <p v-if="collections.length === 0" class="py-8 text-center text-neutral-600">
        {{ t('lingo.noCourses') }}
      </p>
    </LingoFeedLayout>
  </LingoLayout>
</template>

<script setup lang="ts">
import PageSkeleton from '@/components/skeletons/PageSkeleton.vue'
import { createIdleLiveSearchBlur } from '@/utils/liveSearchBlur'
import { Input } from '@packages/ui'
import LingoCatalogControls from '@/components/LingoCatalogControls.vue'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import LingoLayout from '@/components/LingoLayout.vue'
import LingoFeedLayout from '@/components/LingoFeedLayout.vue'
import LingoCourseCard from '@/components/LingoCourseCard.vue'
import PaginationComponent from '@/components/PaginationComponent.vue'
import { getPublicCollections } from '@/api'
import { useSeoHead } from '@/composables/useSeoHead'
import { useLingoProgress } from '@/composables/useLingoProgress'
import { useAuth } from '@/composables/useAuth'

const router = useRouter()
const { t } = useI18n()
const { activeCourseId, setActiveCourse } = useLingoProgress()
const auth = useAuth()

const SEGMENT_STORAGE_KEY = 'lingo-catalog-segment'

const segment = ref('courses')
const collections = ref([])
const isLoading = ref(true)
const hasLoadedOnce = ref(false)
const isReady = computed(() => hasLoadedOnce.value && !auth.state.isLoading)
/** Aside/chrome that must swap with the grid, not ahead of it (§8.2). */
const displayedSegment = ref(segment.value)
const isSelecting = ref(false)
const sortBy = ref('recently_studied')
const searchQuery = ref('')
const currentPage = ref(1)
const perPage = ref(12)
const totalCollections = ref(0)
const totalPages = computed(() => Math.max(1, Math.ceil(totalCollections.value / perPage.value)))
let searchDebounceTimer = null
let loadRequestId = 0

async function loadCollections() {
  const requestId = ++loadRequestId
  // Always mark busy for a11y; the grid stays until replace (brandbook §8.2).
  isLoading.value = true
  const nextSegment = segment.value
  try {
    // Courses: public collections with flashcards. Collections: full public catalog.
    // Search always applies to the active tab (name/description ILIKE + flashcards filter).
    const response = await getPublicCollections({
      sort: sortBy.value,
      page: currentPage.value,
      per_page: perPage.value,
      search: searchQuery.value.trim() || undefined,
      has_flashcards_only: nextSegment === 'courses' ? true : undefined,
    })
    if (requestId !== loadRequestId) return
    collections.value = response.data.collections || []
    totalCollections.value = Number(response.data.total || 0)
    displayedSegment.value = nextSegment

    if (collections.value.length === 0 && totalCollections.value > 0 && currentPage.value > 1) {
      currentPage.value = Math.max(1, totalPages.value)
      await loadCollections()
      return
    }
  } catch (e) {
    if (requestId !== loadRequestId) return
    console.error(e)
    collections.value = []
    totalCollections.value = 0
    displayedSegment.value = nextSegment
  } finally {
    if (requestId === loadRequestId) {
      isLoading.value = false
      hasLoadedOnce.value = true
    }
  }
}

function prevPage() {
  if (currentPage.value <= 1) return
  currentPage.value -= 1
  loadCollections()
}

function nextPage() {
  if (currentPage.value >= totalPages.value) return
  currentPage.value += 1
  loadCollections()
}

function onSelectCourse(id) {
  if (isSelecting.value) return
  const collection = collections.value.find((c) => c.collection_id === id)
  isSelecting.value = true
  setActiveCourse(id, collection?.name || '')
  router.push(`/collections/${id}/lingo/levels`)
  isSelecting.value = false
}

const catalogTitle = computed(() =>
  displayedSegment.value === 'collections'
    ? t('collectionList.catalogCollections')
    : t('lingo.courses')
)
useSeoHead({ title: catalogTitle })

watch(segment, (val) => {
  if (typeof localStorage !== 'undefined') localStorage.setItem(SEGMENT_STORAGE_KEY, val)
})

watch([segment, sortBy], () => {
  currentPage.value = 1
  loadCollections()
})

watch(searchQuery, () => {
  if (searchDebounceTimer) clearTimeout(searchDebounceTimer)
  searchDebounceTimer = setTimeout(() => {
    currentPage.value = 1
    loadCollections()
  }, 300)
})

onMounted(() => {
  // Hydrate the same default as SSG. Changing segment triggers the initial request.
  if (localStorage.getItem(SEGMENT_STORAGE_KEY) === 'collections') segment.value = 'collections'
  else void loadCollections()
})

onBeforeUnmount(() => {
  if (searchDebounceTimer) clearTimeout(searchDebounceTimer)
})

// Once the user stops typing in the live search, drop focus so the mobile keyboard closes.
const idleSearchBlur = createIdleLiveSearchBlur()
watch(searchQuery, (q) => idleSearchBlur.schedule(q))
onBeforeUnmount(() => idleSearchBlur.cancel())
</script>

<style>
.lingo-course-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 240px), 1fr));
  gap: 1rem;
}
</style>
