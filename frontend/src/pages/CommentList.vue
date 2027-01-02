<template>
  <!--
    Standalone + definition: AssistantChat-style sidebar (definition) + main (comments).
    Mobile: off-canvas drawer with header toggle. Desktop: in-flow sidebar.
    Embedded / no definition: simple stacked layout.
  -->
  <div :class="embedded ? undefined : useDefinitionSidebar ? 'discussion-page' : 'feed-page'">
    <h1 v-if="!embedded && !showDiscussionHeader" class="sr-only">{{ pageTitle }}</h1>
    <!-- Definition sidebar (standalone only) -->
    <template v-if="useDefinitionSidebar">
      <div
        v-if="definitionSidebarOpen"
        class="discussion-sidebar-backdrop"
        aria-hidden="true"
        @click="definitionSidebarOpen = false"
      />
      <aside
        :class="['discussion-sidebar', definitionSidebarOpen ? 'discussion-sidebar--open' : null]"
        :aria-label="t('commentList.definitionPanel')"
      >
        <AppSidebarHeader
          class="lg:hidden"
          :show-close="true"
          :close-label="t('commentList.closeDefinition')"
          :title="t('commentList.definitionPanel')"
          @close="definitionSidebarOpen = false"
        />

        <div class="discussion-sidebar__body discussion-definition-scroll">
          <DefinitionCard
            v-if="valsiDetails && definitionDetails"
            :definition="definitionDetails"
            :languages="languages"
            :disable-discussion-button="true"
            :disable-discussion-toolbar-button="true"
            :disable-toolbar="true"
            :disable-border="true"
            :show-definition-number="true"
          />
        </div>

        <div v-if="showTopLevelComposer && isDesktop" class="discussion-sidebar__composer">
          <CommentForm
            :key="composerKey"
            :is-submitting="submittingParent === null"
            :initial-values="newComment"
            :disable-border="true"
            @submit="submitComment"
            @cancel="resetComposerState"
          />
        </div>
      </aside>
    </template>

    <!-- Embedded: definition stacked above comments -->
    <div v-if="embedded && showDefinitionPanel" class="mb-4">
      <div v-if="valsiDetails" class="mb-2 px-1">
        <h2 v-if="!definitionId" class="text-lg font-bold space-x-2 select-none leading-snug">
          <span class="text-gray-500 italic">{{ t('commentList.discussingEntry') }}</span>
          <RouterLink
            v-if="valsiDetails.valsiid"
            :to="valsiPagePath"
            class="text-blue-700 hover:text-blue-800 hover:underline"
          >
            {{ valsiDetails.word }}
          </RouterLink>
          <span v-else class="text-blue-700"> {{ valsiDetails.word }} </span>
        </h2>
        <h2 v-else class="text-lg font-bold space-x-2 select-none leading-snug">
          <span class="text-gray-500 italic">{{ t('commentList.discussingDefinition') }}</span>
        </h2>
      </div>
      <div v-if="valsiDetails && definitionDetails" class="discussion-definition-scroll max-h-60">
        <DefinitionCard
          :definition="definitionDetails"
          :languages="languages"
          :disable-discussion-button="true"
          :disable-discussion-toolbar-button="true"
          :disable-toolbar="true"
          :disable-border="true"
          :show-definition-number="true"
        />
      </div>
    </div>

    <!-- Main column -->
    <div
      :class="
        embedded
          ? undefined
          : useDefinitionSidebar
            ? 'discussion-main'
            : 'flex min-h-0 w-full flex-1 flex-col'
      "
    >
      <header
        v-if="showDiscussionHeader"
        class="discussion-main__header"
        :class="{
          'max-[480px]:flex-wrap': showFreeHeader,
          'discussion-main__header--tap-open':
            useDefinitionSidebar && !isDesktop && !definitionSidebarOpen,
        }"
        @click="onDiscussionHeaderClick"
      >
        <Button
          v-if="useDefinitionSidebar"
          variant="assistant-icon-header"
          type="button"
          class="discussion-sidebar-toggle"
          :aria-label="t('commentList.openDefinition')"
          :aria-expanded="definitionSidebarOpen || isDesktop"
          :disabled="definitionSidebarOpen || isDesktop"
          @click="definitionSidebarOpen = true"
        >
          <PanelLeft class="h-5 w-5" />
        </Button>

        <h1 class="discussion-main__title" :class="{ 'max-[480px]:basis-full': showFreeHeader }">
          <template v-if="showFreeHeader">
            <span class="discussion-main__title-label">{{ t('commentList.freeDiscussion') }}</span>
            <span v-if="freeSubject" class="discussion-main__title-word" :title="freeSubject">{{
              freeSubject
            }}</span>
          </template>
          <template v-else-if="!definitionId">
            <span class="discussion-main__title-label">{{ t('commentList.discussingEntry') }}</span>
            <RouterLink
              v-if="valsiDetails?.valsiid"
              :to="valsiPagePath"
              class="discussion-main__title-word discussion-main__title-word--link"
              :title="valsiDetails.word"
              @click="onTitleWordClick"
            >
              {{ valsiDetails.word }}
            </RouterLink>
            <span
              v-else-if="valsiDetails?.word"
              class="discussion-main__title-word discussion-main__title-word--link"
              :title="valsiDetails.word"
              >{{ valsiDetails.word }}</span
            >
          </template>
          <template v-else>
            <span class="discussion-main__title-label">{{
              t('commentList.discussingDefinition')
            }}</span>
            <span
              v-if="valsiDetails?.word"
              class="discussion-main__title-word"
              :title="valsiDetails.word"
              >{{ valsiDetails.word }}</span
            >
          </template>
        </h1>

        <div class="discussion-main__header-actions ml-auto" @click.stop>
          <Checkbox
            checkbox-class="ui-btn--toolbar shrink-0"
            class="checkmark-aqua"
            :model-value="!flatStyle && !flatStyleEnforced"
            :disabled="flatStyleEnforced"
            @update:model-value="toggleFlatStyle"
          >
            <span>{{ t('commentList.threaded') }}</span>
          </Checkbox>
          <Button
            v-if="currentComment?.parent_id"
            variant="toolbar"
            :aria-label="t('commentList.parent')"
            class="shrink-0"
            @click="goToParent"
          >
            <ArrowLeft class="h-4 w-4" />
            <span class="hidden sm:inline">{{ t('commentList.parent') }}</span>
          </Button>
          <Button
            v-if="rootQuery"
            variant="toolbar"
            type="button"
            class="shrink-0"
            :aria-label="t('commentList.waveRoot')"
            @click="goToRoot"
          >
            <Home class="h-4 w-4" />
            <span class="hidden sm:inline">{{ t('commentList.waveRoot') }}</span>
          </Button>
        </div>
      </header>

      <component :is="embedded ? 'div' : FeedPageBody">
        <!-- Actions when no definition sidebar (collection / embedded) -->
        <div
          v-if="showBodyActionBar"
          class="mb-4 flex w-full flex-wrap justify-center gap-2 lg:w-auto"
        >
          <Checkbox
            v-if="showThreadedInBody"
            checkbox-class="ui-btn--toolbar shrink-0"
            class="checkmark-aqua"
            :model-value="!flatStyle && !flatStyleEnforced"
            :disabled="flatStyleEnforced"
            @update:model-value="toggleFlatStyle"
          >
            <span>{{ t('commentList.threaded') }}</span>
          </Checkbox>
          <Button
            v-if="currentComment?.parent_id"
            variant="toolbar"
            :aria-label="t('commentList.parent')"
            class="shrink-0"
            @click="goToParent"
          >
            <ArrowLeft class="h-4 w-4" /> {{ t('commentList.parent') }}
          </Button>
          <Button
            v-if="rootQuery"
            variant="toolbar"
            type="button"
            class="shrink-0"
            :aria-label="t('commentList.waveRoot')"
            @click="goToRoot"
          >
            <Home class="h-4 w-4" /> {{ t('commentList.waveRoot') }}
          </Button>
        </div>

        <div v-if="showTopLevelComposer && !composerInSidebar" class="mb-4">
          <CommentForm
            :key="composerKey"
            :is-submitting="submittingParent === null"
            :initial-values="newComment"
            class="border border-blue-200 rounded-lg shadow-sm"
            @submit="submitComment"
            @cancel="resetComposerState"
          />
        </div>

        <div class="space-y-4">
          <div
            class="comment-list-feed"
            :class="{
              'comment-list-feed--embedded': embedded,
              'comment-list-feed--empty': !embedded && !isLoading && !comments.length,
            }"
            :role="isLoading ? 'status' : undefined"
            :aria-busy="isLoading || undefined"
            :aria-live="isLoading ? 'polite' : undefined"
          >
            <template v-if="isLoading">
              <SkeletonActivityItem v-for="n in skeletonCount" :key="`comment-skel-${n}`" />
              <span class="sr-only">{{ t('components.loadingSpinner.loadingDefault') }}</span>
            </template>
            <div v-else-if="comments.length === 0" class="comment-list-status-panel">
              <MessageSquare class="comment-list-status-panel__icon" aria-hidden="true" />
              <p class="comment-list-status-panel__text">{{ t('commentList.noComments') }}</p>
            </div>
            <template v-else-if="commentId > 0">
              <div
                v-for="comment in targetCommentThread"
                :key="comment.comment_id"
                class="relative"
              >
                <div
                  :style="{ marginLeft: `${flatStyle ? 0 : getReplyMargin(comment.level)}rem` }"
                  @mouseup="handleTextSelection(comment.comment_id, $event)"
                >
                  <CommentItem
                    :comment="comment"
                    :valsi-id="valsiId"
                    :natlang-word-id="natlangWordId"
                    :definition-id="definitionId"
                    :reply-enabled="true"
                    :reply-expanded="replyToId === comment.comment_id && !replyCollapsed"
                    :flat-style="flatStyle"
                    @reply="toggleReply"
                  />
                  <div
                    v-if="replyToId === comment.comment_id"
                    v-show="!replyCollapsed"
                    class="ml-4"
                  >
                    <CommentForm
                      autofocus
                      :is-submitting="submittingParent === comment.comment_id"
                      :initial-values="replyDraft"
                      :is-reply="true"
                      @submit="submitComment($event, comment.comment_id)"
                      @cancel="cancelReply"
                    />
                  </div>
                </div>
              </div>
            </template>
            <template v-else>
              <div v-for="comment in processedComments" :key="comment.comment_id" class="relative">
                <div
                  :style="{ marginLeft: `${getReplyMargin(comment.level)}rem` }"
                  @mouseup="handleTextSelection(comment.comment_id, $event)"
                >
                  <CommentItem
                    :comment="comment"
                    :level="comment.level"
                    :valsi-id="valsiId"
                    :natlang-word-id="natlangWordId"
                    :definition-id="definitionId"
                    :reply-enabled="true"
                    :reply-expanded="replyToId === comment.comment_id && !replyCollapsed"
                    :flat-style="flatStyle"
                    @reply="toggleReply"
                  />
                  <div
                    v-if="replyToId === comment.comment_id"
                    v-show="!replyCollapsed"
                    class="ml-4"
                  >
                    <CommentForm
                      autofocus
                      :is-submitting="submittingParent === comment.comment_id"
                      :initial-values="replyDraft"
                      :is-reply="true"
                      @submit="submitComment($event, comment.comment_id)"
                      @cancel="cancelReply"
                    />
                  </div>
                </div>
              </div>
            </template>
          </div>

          <div v-if="embedded && !isLoading && totalPages > 1" class="mt-6">
            <PaginationComponent
              :current-page="currentPage"
              :total-pages="totalPages"
              :total="total"
              :per-page="perPage"
              @prev="changePage(currentPage - 1)"
              @next="changePage(currentPage + 1)"
            />
          </div>

          <div
            v-if="quotePosition.visible"
            class="fixed z-50"
            :style="{
              left: `${quotePosition.x}px`,
              top: `${quotePosition.y}px`,
            }"
          >
            <Button
              variant="neutral"
              class="text-sm px-2 py-1 hover:bg-gray-100 rounded-md flex items-center"
              @click="handleQuote"
            >
              <Quote class="w-4 h-4 mr-1" /> {{ t('commentList.quoteSelectedText') }}
            </Button>
          </div>
        </div>
      </component>

      <PaginationComponent
        v-if="!embedded && !isLoading && totalPages > 1"
        :current-page="currentPage"
        :total-pages="totalPages"
        :total="total"
        :per-page="perPage"
        @prev="changePage(currentPage - 1)"
        @next="changePage(currentPage + 1)"
      />
      <div v-if="!embedded" ref="paginationHost" class="contents" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { Button, Checkbox } from '@packages/ui'
import { ArrowLeft, Home, MessageSquare, PanelLeft, Quote } from '@lucide/vue'
import { useMediaQuery, onKeyStroke } from '@vueuse/core'
import { ref, computed, onMounted, nextTick, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'

import {
  addComment,
  fetchComments,
  getValsiAndDefinitionDetails as getEntriesAndDefinitionDetails,
  getLanguages,
} from '@/api'
import AppSidebarHeader from '@/components/AppSidebarHeader.vue'
import { quoteSelection } from '@/utils/commentMarkdown'
import CommentForm from '@/components/CommentForm.vue'
import CommentItem from '@/components/CommentItem.vue'
import SkeletonActivityItem from '@/components/activity/SkeletonActivityItem.vue'
import DefinitionCard from '@/components/DefinitionCard.vue'
import FeedPageBody from '@/components/layout/FeedPageBody.vue'
import { useFeedPaginationHost } from '@/composables/useFeedPaginationHost'
import PaginationComponent from '@/components/PaginationComponent.vue'
import { useAuth } from '@/composables/useAuth'
import { useError } from '@/composables/useError'
import { useSeoHead } from '@/composables/useSeoHead'
import { freeDiscussionSubject, hasThreadScope, waveRootQuery } from '@/utils/discussion'
import { queryStr } from '@/utils/routeQuery'

// Props
const props = defineProps({
  valsiId: {
    type: Number,
    default: 0,
  },
  natlangWordId: {
    type: Number,
    default: 0,
  },
  definitionId: {
    type: Number,
    default: 0,
  },
  definitionLinkId: {
    type: Number,
    default: 0,
  },
  commentId: {
    type: Number,
    default: 0,
  },
  scrollTo: {
    type: Number,
    default: 0,
  },
  threadId: {
    type: Number,
    default: 0,
  },
  collectionId: {
    type: Number,
    default: 0,
  },
  embedded: {
    type: Boolean,
    default: false,
  },
  initialSubject: {
    type: String,
    default: '',
  },
})

/** Match reserved `.comment-list-feed` height (embedded modal: 2 rows; full page: 3). */
const skeletonCount = computed(() => (props.embedded ? 2 : 3))

// Standalone pages dock pagination; embedded lists use an ancestor host when one exists.
const paginationHost = props.embedded ? undefined : useFeedPaginationHost()

// Setup
const route = useRoute()
const router = useRouter()
const auth = useAuth()
const { showError } = useError() // Get showError function
const { t, locale } = useI18n()

const levelMap = new Map()

// State
const lastBuildQuery = ref('')
const comments = ref([])
const freeSubject = ref<string | null>(null)
const isLoading = ref(hasThreadScope(props))
const replyToId = ref<number | null>(null)
const replyCollapsed = ref(false)
const composerKey = ref(0)
// undefined is idle, null is a top-level post, a comment ID is a reply.
const submittingParent = ref<number | null>()
const newComment = ref({
  subject: '',
  content: '',
})
const flatStyle = ref(
  typeof window === 'undefined' ? false : localStorage.getItem('commentFlatStyle') === 'true'
)
const flatStyleEnforced = ref(false)
const selectedCommentId = ref(null)
const selectedText = ref('')
const quotePosition = ref({ x: 0, y: 0, visible: false })

const toggleFlatStyle = () => {
  if (typeof window === 'undefined') return

  flatStyle.value = !flatStyle.value
  localStorage.setItem('commentFlatStyle', String(flatStyle.value))
}

const processedComments = ref([])

const processComments = (
  comments: Array<Record<string, unknown> & { comment_id: number; parent_id: number }>,
  isFlat: boolean
) => {
  levelMap.clear()
  return comments.map((comment) => {
    let level = 0
    if (!isFlat && comment.parent_id !== 0) {
      level = (levelMap.get(comment.parent_id) || 0) + 1
    }
    levelMap.set(comment.comment_id, level)
    return {
      ...comment,
      level: isFlat ? 0 : level,
    }
  })
}

// For single comment thread view
const targetCommentThread = computed(() => {
  if (!props.commentId) return []

  // Create a map for quick parent lookup
  const parentMap = new Map()
  comments.value.forEach((comment) => {
    if (!parentMap.has(comment.parent_id)) {
      parentMap.set(comment.parent_id, [])
    }
    parentMap.get(comment.parent_id).push(comment)
  })

  // Calculate levels using the same approach as processedComments
  const processLevel = (comment) => {
    let level = 0
    if (comment.parent_id !== 0) {
      level = (levelMap.get(comment.parent_id) || 0) + 1
    }
    levelMap.set(comment.comment_id, level)
    return level
  }

  // Start with target comment and add all related comments
  const thread = comments.value.map((comment) => ({
    ...comment,
    level: processLevel(comment),
  }))

  return thread
})

const scrollToComment = async (commentId: number | string) => {
  // Wait for Vue to update the DOM
  await nextTick()
  // Wait an additional tick to ensure comments are rendered
  await nextTick()

  const commentElement = document.querySelector(`[data-comment-id="${String(commentId)}"]`)

  if (commentElement) {
    // Add a small delay to ensure smooth scrolling
    setTimeout(() => {
      commentElement.scrollIntoView({
        behavior: 'instant',
        block: 'start',
        inline: 'nearest',
      })
      commentElement.classList.add('highlight-comment')
      setTimeout(() => commentElement.classList.remove('highlight-comment'), 5800)
    }, 100)
  }
}

const getReplyMargin = (level: number) => {
  return Math.min(Math.max(level - 1, 0) * 2, 8)
}

const hasDiscussionContext = computed(
  () =>
    !!(
      props.valsiId ||
      props.definitionId ||
      props.collectionId ||
      props.natlangWordId ||
      props.definitionLinkId
    )
)

const showTopLevelComposer = computed(() => auth.state.isLoggedIn && hasDiscussionContext.value)

/** Scroll the comments body only. */
function scrollCommentsBodyToTop() {
  if (typeof document === 'undefined') return
  if (props.embedded) return
  const el = document.querySelector('.feed-page__body')
  if (el) el.scrollTo({ top: 0, left: 0, behavior: 'smooth' })
  else window.scrollTo({ top: 0, left: 0, behavior: 'smooth' })
}

const isDesktop = useMediaQuery('(min-width: 1024px)')
const definitionSidebarOpen = ref(false)

function openDefinitionSidebar() {
  if (isDesktop.value || definitionSidebarOpen.value) return
  definitionSidebarOpen.value = true
}

/** Mobile: tap header (outside actions) to open the definition drawer. */
function onDiscussionHeaderClick() {
  if (useDefinitionSidebar.value) openDefinitionSidebar()
}

/** Mobile: title word opens the drawer instead of navigating away. */
function onTitleWordClick(event: MouseEvent) {
  if (isDesktop.value) return
  event.preventDefault()
  openDefinitionSidebar()
}

onKeyStroke('Escape', (e) => {
  if (props.embedded || isDesktop.value || !definitionSidebarOpen.value) return
  e.preventDefault()
  definitionSidebarOpen.value = false
})

watch(isDesktop, (desktop) => {
  if (desktop) definitionSidebarOpen.value = false
})

const handleTextSelection = (commentId: number, event: MouseEvent) => {
  const selection = window.getSelection()
  if (selection?.toString().trim() && selection.rangeCount > 0) {
    const range = selection.getRangeAt(0)
    if ((event.currentTarget as Node).contains(range.commonAncestorContainer)) {
      selectedText.value = selection.toString().trim()
      selectedCommentId.value = commentId
      const rect = range.getBoundingClientRect()
      quotePosition.value = {
        x: rect.left,
        y: Math.max(4, rect.top - 40),
        visible: true,
      }
    } else {
      quotePosition.value.visible = false
    }
  } else {
    quotePosition.value.visible = false
  }
}

const replyDraft = ref({ subject: '', content: '' })

const handleQuote = () => {
  if (!selectedText.value || !selectedCommentId.value) return
  openReply(selectedCommentId.value, quoteSelection(selectedText.value))
  selectedText.value = ''
  quotePosition.value.visible = false
}

const openReply = (commentId: number, content = '') => {
  replyToId.value = commentId
  replyCollapsed.value = false
  replyDraft.value = { subject: '', content }
}

const toggleReply = (commentId: number) => {
  if (replyToId.value !== commentId) {
    openReply(commentId)
    return
  }
  // Keep the mounted editor and its selection while the draft is hidden.
  replyCollapsed.value = !replyCollapsed.value
  quotePosition.value.visible = false
}

let fetchVersion = 0
const performFetchComments = async (isInitialLoad = false) => {
  if (typeof window === 'undefined') return

  const version = ++fetchVersion
  if (!hasThreadScope(props)) {
    lastBuildQuery.value = ''
    comments.value = []
    processedComments.value = []
    total.value = 0
    isLoading.value = false
    return
  }
  const effectiveScroll = props.scrollTo
  try {
    const buildQuery = buildQueryString(!isInitialLoad)

    // Only update comments if they've actually changed
    if (lastBuildQuery.value !== buildQuery) {
      const response = await fetchComments(buildQuery)
      if (version !== fetchVersion) return
      lastBuildQuery.value = buildQuery
      comments.value = response.data.comments
      freeSubject.value = freeDiscussionSubject(response.data)
      total.value = response.data.total
      currentPage.value = response.data.page ?? currentPage.value

      const unflattenedComments = processComments(response.data.comments, false)
      const maxLevel = unflattenedComments.reduce((max, comment) => Math.max(max, comment.level), 0)
      if (maxLevel > 4) {
        flatStyle.value = true
        processedComments.value = processComments(response.data.comments, true)
        flatStyleEnforced.value = true
      } else {
        const preferFlat = localStorage.getItem('commentFlatStyle') === 'true'
        flatStyle.value = preferFlat
        flatStyleEnforced.value = false
        processedComments.value = preferFlat
          ? processComments(response.data.comments, true)
          : unflattenedComments
      }
    }

    await nextTick()

    if (effectiveScroll > 0) {
      // Add a small delay to ensure smooth scrolling
      setTimeout(() => {
        if (version === fetchVersion) scrollToComment(effectiveScroll)
      }, 50)
    }

    if (isInitialLoad && route.query.reply_to) {
      const replyTo = Number(queryStr(route.query.reply_to)) || 0
      if (replyTo > 0) {
        openReply(replyTo)
      }
    }
  } catch (error) {
    console.error('Error fetching comments:', error)
  } finally {
    if (version === fetchVersion) isLoading.value = false
  }
}

const currentPage = ref(1)
const perPage = ref(10)
const total = ref(0)

const currentComment = computed(() =>
  comments.value.find((c) => c.comment_id === (props.scrollTo || props.commentId))
)
const rootQuery = computed(() => {
  if (!props.threadId && !props.commentId) return
  return waveRootQuery(route.query, currentComment.value ?? comments.value[0], currentPage.value)
})

const totalPages = computed(() => Math.ceil(total.value / perPage.value))

const buildQueryString = (includePage = true) => {
  const params = new URLSearchParams()
  if (props.valsiId) params.append('valsi_id', String(props.valsiId))
  if (props.natlangWordId) params.append('natlang_word_id', String(props.natlangWordId))
  if (props.definitionId) params.append('definition_id', String(props.definitionId))
  if (props.definitionLinkId) params.append('definition_link_id', String(props.definitionLinkId))
  if (props.collectionId) params.append('collection_id', String(props.collectionId))
  if (props.commentId) params.append('comment_id', String(props.commentId))
  if (props.scrollTo) params.append('scroll_to', String(props.scrollTo))
  if (props.threadId) params.append('thread_id', String(props.threadId))
  if (includePage) {
    params.append('page', String(currentPage.value))
  }
  params.append('per_page', String(perPage.value))

  return params.toString()
}

const changePage = (page: number) => {
  currentPage.value = page
  // Subsequent page changes should include page parameter
  performFetchComments(false)
  scrollCommentsBodyToTop()
}

const submitComment = async (
  formData: { subject: string; content: { type: string; data: string }[] },
  parentId: number | null = null
) => {
  if (submittingParent.value !== undefined) return
  try {
    submittingParent.value = parentId
    const response = await addComment({
      valsi_id: props.valsiId || undefined,
      natlang_word_id: props.natlangWordId || undefined,
      definition_id: props.definitionId || undefined,
      definition_link_id: props.definitionLinkId || undefined,
      collection_id: props.collectionId || undefined,
      parent_id: parentId ?? undefined,
      subject: formData.subject,
      content: formData.content,
    })
    if (response.status === 200) {
      const newCommentId = response.data.comment_id
      lastBuildQuery.value = ''
      await performFetchComments(false)
      if (parentId === null) resetComposerState()
      else if (replyToId.value === parentId) cancelReply()
      router.replace({
        query: {
          ...route.query,
          thread_id: response.data.thread_id,
          comment_id: response.data.comment_id,
          scroll_to: newCommentId,
        },
      })
      await nextTick()
      scrollToComment(newCommentId)
    }
  } catch (error) {
    console.error('Error submitting comment:', error)
    showError(
      error.response?.data?.error || 'Failed to submit comment',
      error.response?.data?.details
    )
  } finally {
    submittingParent.value = undefined
  }
}

const resetComposerState = () => {
  newComment.value = { subject: '', content: '' }
  quotePosition.value.visible = false
  composerKey.value += 1
}

const cancelReply = () => {
  replyToId.value = null
  quotePosition.value.visible = false
}

const goToParent = () => {
  const parent = currentComment.value?.parent_id
  if (!parent) return
  router.push({
    query: { ...route.query, comment_id: parent, scroll_to: parent, reply_to: undefined },
  })
}

const goToRoot = async () => {
  if (!rootQuery.value) return
  await router.push({ query: rootQuery.value })
  if (currentPage.value > 1) changePage(1)
  else scrollCommentsBodyToTop()
}

const languages = ref([])
const valsiDetails = ref(null)
const valsiPagePath = computed(() => {
  const entry = valsiDetails.value
  if (!entry) return ''
  const namespace = entry.type_name === 'wiki' ? 'wiki' : 'valsi'
  return `/${namespace}/${encodeURIComponent(entry.word.replace(/ /g, '_'))}`
})
const definitionDetails = ref(null)

/** Route expects definition context (sidebar / embedded strip). */
const expectsDefinitionPanel = computed(() => !!(props.valsiId || props.definitionId))

/** Show definition UI when route expects it, or once details have arrived. */
const showDefinitionPanel = computed(
  () =>
    expectsDefinitionPanel.value ||
    (props.embedded && !!(valsiDetails.value || definitionDetails.value))
)

/** Standalone page with a definition sidebar (AssistantChat drawer pattern). */
const useDefinitionSidebar = computed(() => !props.embedded && showDefinitionPanel.value)

const showFreeHeader = computed(
  () =>
    !props.embedded &&
    !hasDiscussionContext.value &&
    !!(props.threadId || props.commentId) &&
    freeSubject.value !== null
)
const showDiscussionHeader = computed(() => useDefinitionSidebar.value || showFreeHeader.value)

/** Top-level composer sits in the sidebar on desktop when that panel is in-flow. */
const composerInSidebar = computed(() => useDefinitionSidebar.value && isDesktop.value)

/** Threaded in the body when there is no definition sidebar to host toolbar controls. */
const showThreadedInBody = computed(() => !showDiscussionHeader.value && hasThreadScope(props))

/** Parent/root / Threaded in body when sidebar is not hosting them. */
const showBodyActionBar = computed(
  () => showThreadedInBody.value || (!showDiscussionHeader.value && props.commentId > 0)
)

watch(flatStyle, () => {
  processedComments.value = processComments(comments.value, flatStyle.value)
})

// SEO: title and description at least as informative as the page content
const pageTitle = computed(() => {
  if (showFreeHeader.value) return freeSubject.value || t('commentList.freeDiscussion')
  if (valsiDetails.value?.word) {
    if (definitionDetails.value) {
      return t('commentList.titleDefinition', { word: valsiDetails.value.word })
    }
    return t('commentList.titleEntry', { word: valsiDetails.value.word })
  }
  return t('commentList.titleDefault')
})

const metaDescription = computed(() => {
  if (valsiDetails.value?.word) {
    if (definitionDetails.value) {
      return t('commentList.metaDescriptionDefinition', { word: valsiDetails.value.word })
    }
    return t('commentList.metaDescriptionEntry', { word: valsiDetails.value.word })
  }
  return t('commentList.metaDescriptionDefault')
})

const discussionPath = computed(() => {
  const params = new URLSearchParams()
  for (const key of [
    'valsi_id',
    'natlang_word_id',
    'definition_id',
    'collection_id',
    'comment_id',
    'thread_id',
  ]) {
    const value = queryStr(route.query[key])
    if (/^[1-9]\d*$/.test(value)) params.set(key, value)
  }
  return `${route.path.endsWith('/thread') ? '/comments/thread' : '/comments'}${params.size ? '?' + params : ''}`
})

if (!props.embedded) {
  useSeoHead({
    pathWithoutLocale: discussionPath,
    title: pageTitle,
    description: metaDescription,
    canonical: () => `/${locale.value}${discussionPath.value}`,
  })
}

const fetchDefinitionsAndDetails = async () => {
  if (!props.valsiId) return
  try {
    const detailsPromise = getEntriesAndDefinitionDetails(props.valsiId, props.definitionId)
    const langsPromise = getLanguages()
    const result = await detailsPromise
    valsiDetails.value = result.valsi.valsi
    definitionDetails.value = result.definition
    const langsResponse = await langsPromise
    languages.value = langsResponse.data
  } catch (error) {
    console.error('Error fetching details:', error)
  }
}

onMounted(async () => {
  if (props.initialSubject && !newComment.value.subject) {
    newComment.value.subject = props.initialSubject
  }
  await fetchDefinitionsAndDetails()
  if (props.embedded) await performFetchComments(true)
})

// Both standalone URLs use the same validated route props.
if (!props.embedded) {
  watch(
    () => buildQueryString(false),
    () => {
      currentPage.value = 1
      freeSubject.value = null
      void performFetchComments(true)
    },
    { immediate: true }
  )
}
</script>

<style>
/* Place the notice only once the standalone discussion has its final height. */
.feed-page__column:has(.comment-list-feed[aria-busy='true']:not(.comment-list-feed--embedded))
  + .public-domain-notice {
  display: none;
}

.comment-list-feed.comment-list-feed--empty {
  min-height: 10rem;
}

:root {
  --max-reply-margin: 8rem;
}

@media (max-width: 768px) {
  :root {
    --max-reply-margin: 6rem;
  }
}
</style>
