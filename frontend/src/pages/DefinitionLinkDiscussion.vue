<template>
  <div class="feed-page">
    <FeedPageBody>
      <div class="max-w-7xl mx-auto sm:px-6 lg:px-8 py-2 sm:py-8">
        <!-- Header with definitions being discussed -->
        <div class="mb-8">
          <div v-if="linkDetails" class="space-y-6">
            <h1 class="text-3xl font-semibold text-gray-900 tracking-tight mb-4">
              {{ t('definitionLinkDiscussion.title') }}
            </h1>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-6 items-stretch">
              <!-- First Definition -->
              <div class="flex flex-col">
                <h2 class="text-lg font-semibold text-gray-700 mb-2 flex items-center">
                  <span
                    class="bg-blue-100 text-blue-800 text-xs font-medium mr-2 px-2.5 py-0.5 rounded-full"
                    >1</span
                  >
                  {{ linkDetails.def1_word }}
                </h2>

                <div
                  class="flex-grow p-4 bg-white rounded-xl shadow-sm border border-gray-100 hover:shadow-md transition-shadow duration-200"
                >
                  <!-- eslint-disable vue/no-v-html -->
                  <div
                    class="prose prose-sm max-w-none text-gray-600"
                    v-html="renderMarkdown(linkDetails.def1_content)"
                  ></div>
                  <!-- eslint-enable vue/no-v-html -->

                  <div class="mt-4">
                    <RouterLink
                      :to="`/valsi/${linkDetails.def1_word.replace(/ /g, '_')}`"
                      class="text-blue-600 hover:text-blue-700 text-sm font-medium inline-flex items-center"
                    >
                      {{ t('definitionLinkDiscussion.viewEntry') }}
                      <ArrowUpRight class="ml-1 h-3 w-3" />
                    </RouterLink>
                  </div>
                </div>
              </div>
              <!-- Second Definition -->
              <div class="flex flex-col">
                <h2 class="text-lg font-semibold text-gray-700 mb-2 flex items-center">
                  <span
                    class="bg-purple-100 text-purple-800 text-xs font-medium mr-2 px-2.5 py-0.5 rounded-full"
                    >2</span
                  >
                  {{ linkDetails.def2_word }}
                </h2>

                <div
                  class="flex-grow p-4 bg-white rounded-xl shadow-sm border border-gray-100 hover:shadow-md transition-shadow duration-200"
                >
                  <!-- eslint-disable vue/no-v-html -->
                  <div
                    class="prose prose-sm max-w-none text-gray-600"
                    v-html="renderMarkdown(linkDetails.def2_content)"
                  ></div>
                  <!-- eslint-enable vue/no-v-html -->

                  <div class="mt-4">
                    <RouterLink
                      :to="`/valsi/${linkDetails.def2_word.replace(/ /g, '_')}`"
                      class="text-blue-600 hover:text-blue-700 text-sm font-medium inline-flex items-center"
                    >
                      {{ t('definitionLinkDiscussion.viewEntry') }}
                      <ArrowUpRight class="ml-1 h-3 w-3" />
                    </RouterLink>
                  </div>
                </div>
              </div>
            </div>
            <!-- Connection Indicator -->
            <div class="flex justify-center -my-3 relative z-10 pointer-events-none">
              <div class="bg-white p-2 rounded-full border border-gray-200 shadow-sm">
                <LinkIcon class="h-5 w-5 text-gray-400" />
              </div>
            </div>
          </div>
          <!-- Loading: mirror title + two definition cards -->
          <div
            v-else-if="isLoading"
            class="min-h-screen space-y-6"
            aria-busy="true"
            aria-hidden="true"
          >
            <div class="skeleton-bone skeleton-pulse h-9 w-1/3 max-w-xs" />
            <div class="grid grid-cols-1 md:grid-cols-2 gap-6 items-stretch">
              <div v-for="n in 2" :key="n" class="flex flex-col">
                <div class="mb-2 flex items-center gap-2">
                  <div class="skeleton-bone h-5 w-8 rounded-full" />
                  <div class="skeleton-bone h-5 w-28" />
                </div>
                <div
                  class="flex-grow min-h-[10rem] space-y-2 rounded-xl border border-gray-100 bg-white p-4 skeleton-pulse"
                >
                  <div class="skeleton-bone h-4 w-full" />
                  <div class="skeleton-bone h-4 w-5/6" />
                  <div class="skeleton-bone--soft h-4 w-2/3" />
                  <div class="skeleton-bone--soft mt-4 h-4 w-24" />
                </div>
              </div>
            </div>
          </div>
        </div>
        <!-- Main Discussion Area -->
        <div
          v-if="!isLoading"
          class="bg-white rounded-2xl shadow-sm border border-gray-100 overflow-hidden"
        >
          <!-- Discussion Header -->
          <div
            class="px-3 py-3 sm:px-6 sm:py-4 border-b border-gray-100 flex flex-col gap-2 sm:flex-row sm:items-center justify-between bg-gray-50/50"
          >
            <div class="flex items-center space-x-2">
              <MessageCircle class="h-5 w-5 text-blue-500" />
              <h3 class="font-bold text-gray-800">
                {{ t('definitionLinkDiscussion.discussion') }}
              </h3>
              <span
                v-if="!isLoadingComments"
                class="bg-gray-200 text-gray-700 text-xs font-bold px-2 py-0.5 rounded-full"
              >
                {{ totalComments }}
              </span>
            </div>

            <div class="flex items-center justify-between gap-2 sm:gap-3">
              <label class="group inline-flex cursor-pointer items-center gap-2">
                <Checkbox class="peer sr-only" :checked="flatStyle" @change="toggleFlatStyle" />
                <div class="toggle-switch-peer-track" role="presentation" />
                <span class="text-sm text-gray-600 transition-colors group-hover:text-gray-900">{{
                  t('commentList.threaded')
                }}</span>
              </label>
              <Button
                v-if="auth.state.isLoggedIn"
                variant="neutral"
                type="button"
                class="inline-flex items-center gap-2"
                :aria-label="t('commentList.newWave')"
                @click="handleNewTopLevelComment"
              >
                <WaveCreateIcon class="wave-icon h-4 w-4 shrink-0" />
                <span class="hidden sm:inline">{{ t('commentList.newWave') }}</span>
              </Button>
            </div>
          </div>
          <!-- New top-level comment form -->
          <div v-if="showTopLevelForm" class="p-6 bg-blue-50/30 border-b border-gray-100">
            <CommentForm
              autofocus
              :is-submitting="isSubmitting"
              :initial-values="newComment"
              @submit="submitComment"
              @cancel="cancelComment"
            />
          </div>
          <!-- Comments list -->
          <div class="p-3 sm:p-6 min-h-[400px]">
            <div v-if="isLoadingComments" class="flex justify-center items-center py-20">
              <LoadingSpinner variant="inline" />
            </div>
            <template v-else-if="comments.length > 0">
              <div class="space-y-6">
                <div v-for="comment in processedComments" :key="comment.comment_id">
                  <div
                    :style="{ marginLeft: `${getReplyMargin(comment.level)}rem` }"
                    class="transition-colors duration-300"
                  >
                    <CommentItem
                      :comment="comment"
                      :level="comment.level"
                      :definition-link-id="id"
                      :reply-enabled="true"
                      :flat-style="flatStyle"
                      @reply="handleReply"
                    />
                    <!-- Inline reply form -->
                    <transition
                      enter-active-class="transition duration-200 ease-out"
                      enter-from-class="transform -translate-y-2 opacity-0"
                      enter-to-class="transform translate-y-0 opacity-100"
                      leave-active-class="transition duration-150 ease-in"
                      leave-from-class="transform translate-y-0 opacity-100"
                      leave-to-class="transform -translate-y-2 opacity-0"
                    >
                      <div v-if="replyToId === comment.comment_id" class="mt-4 ml-4">
                        <CommentForm
                          autofocus
                          :is-submitting="isSubmitting"
                          :initial-values="newComment"
                          is-reply
                          @submit="submitComment"
                          @cancel="cancelComment"
                        />
                      </div>
                    </transition>
                  </div>
                </div>
              </div>

              <div v-if="totalPages > 1" class="mt-8 pt-6 border-t border-gray-100">
                <PaginationComponent
                  :current-page="currentPage"
                  :total-pages="totalPages"
                  :total="totalComments"
                  :per-page="perPage"
                  @prev="changePage(currentPage - 1)"
                  @next="changePage(currentPage + 1)"
                />
              </div>
            </template>
            <!-- Empty state -->
            <div v-else class="flex flex-col items-center justify-center py-20 text-center">
              <div class="bg-gray-50 rounded-full p-6 mb-4">
                <MessageSquare class="h-12 w-12 text-gray-300" />
              </div>

              <h4 class="text-xl font-bold text-gray-900 mb-2">
                {{ t('commentList.noComments') }}
              </h4>

              <p class="text-gray-500 max-w-sm mb-8">
                {{ t('definitionLinkDiscussion.noCommentsHint') }}
              </p>
              <Button
                v-if="auth.state.isLoggedIn"
                variant="neutral"
                type="button"
                class="inline-flex items-center gap-2 h-12 text-base !px-5 mx-auto"
                :aria-label="t('commentList.newDiscussionWave')"
                @click="handleNewTopLevelComment"
              >
                <WaveCreateIcon class="wave-icon h-6 w-6 shrink-0" />
                <span>{{ t('commentList.newDiscussionWave') }}</span>
              </Button>
            </div>
          </div>
        </div>
      </div>
    </FeedPageBody>
    <div ref="paginationHost" class="contents" />
  </div>
</template>

<script setup lang="ts">
import LoadingSpinner from '@/components/LoadingSpinner.vue'
import { Button, Checkbox, WaveCreateIcon } from '@packages/ui'
import { ArrowUpRight, MessageCircle, MessageSquare, Link as LinkIcon } from '@lucide/vue'
import { ref, computed, onMounted, nextTick, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { Marked } from 'marked'
import { escapeMarkdownAngles, sanitizeHtml } from '@/utils/sanitizeHtml'

import { addComment, fetchComments, getDefinitionLink } from '@/api'
import CommentForm from '@/components/CommentForm.vue'
import CommentItem from '@/components/CommentItem.vue'
import PaginationComponent from '@/components/PaginationComponent.vue'
import FeedPageBody from '@/components/layout/FeedPageBody.vue'
import { useFeedPaginationHost } from '@/composables/useFeedPaginationHost'
import { useAuth } from '@/composables/useAuth'
import { useError } from '@/composables/useError'
import { useSeoHead } from '@/composables/useSeoHead'
import { queryStr } from '@/utils/routeQuery'

const props = defineProps({
  id: {
    type: Number,
    required: true,
  },
})

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const paginationHost = useFeedPaginationHost()
const auth = useAuth()
const { showError } = useError()
const marked = new Marked()

// State
const linkDetails = ref(null)
const comments = ref([])
const processedComments = ref([])
const isLoading = ref(true)
const isLoadingComments = ref(true)
const isSubmitting = ref(false)
const showTopLevelForm = ref(false)
const replyToId = ref(null)
const currentPage = ref(1)
const perPage = ref(10)
const totalComments = ref(0)
const flatStyle = ref(localStorage.getItem('commentFlatStyle') === 'true')
const newComment = ref({ subject: '', content: '' })

// Computed
const totalPages = computed(() => Math.ceil(totalComments.value / perPage.value))

const toggleFlatStyle = () => {
  flatStyle.value = !flatStyle.value
  localStorage.setItem('commentFlatStyle', String(flatStyle.value))
}

const renderMarkdown = (text) => {
  if (!text) return ''
  return sanitizeHtml(marked.parse(escapeMarkdownAngles(text), { async: false }) as string)
}

const getReplyMargin = (level) => {
  return Math.min(Math.max(level - 1, 0) * 1.5, 6)
}

const processComments = (commentsList, isFlat) => {
  const levelMap = new Map()
  return commentsList.map((comment) => {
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

const loadData = async () => {
  isLoading.value = true
  try {
    const response = await getDefinitionLink(props.id)
    linkDetails.value = response.data
  } catch (error) {
    console.error('Error fetching link details:', error)
    showError(t('definitionLinkDiscussion.errorLoadLink'))
  } finally {
    isLoading.value = false
  }
}

const loadComments = async () => {
  isLoadingComments.value = true
  try {
    const params = new URLSearchParams()
    params.append('definition_link_id', String(props.id))
    params.append('page', String(currentPage.value))
    params.append('per_page', String(perPage.value))

    if (route.query.comment_id) params.append('comment_id', queryStr(route.query.comment_id))
    if (route.query.scroll_to) params.append('scroll_to', queryStr(route.query.scroll_to))

    const response = await fetchComments(params.toString())
    comments.value = response.data.comments
    totalComments.value = response.data.total
    processedComments.value = processComments(comments.value, flatStyle.value)

    if (route.query.scroll_to) {
      nextTick(() => scrollToComment(parseInt(queryStr(route.query.scroll_to), 10)))
    }
  } catch (error) {
    console.error('Error fetching comments:', error)
  } finally {
    isLoadingComments.value = false
  }
}

const handleNewTopLevelComment = () => {
  showTopLevelForm.value = true
  replyToId.value = null
  newComment.value = { subject: '', content: '' }
}

const handleReply = (commentId) => {
  replyToId.value = commentId
  newComment.value = { subject: '', content: '' }
  showTopLevelForm.value = false
}

const submitComment = async (formData) => {
  isSubmitting.value = true
  try {
    const response = await addComment({
      definition_link_id: props.id,
      parent_id: replyToId.value || undefined,
      subject: formData.subject,
      content: formData.content,
    })

    if (response.status === 200) {
      cancelComment()
      await loadComments()
      const newId = response.data.comment_id
      router.replace({ query: { ...route.query, scroll_to: newId } })
      nextTick(() => scrollToComment(newId))
    }
  } catch (error) {
    showError(error.response?.data?.error || t('commentList.errorSubmit'))
  } finally {
    isSubmitting.value = false
  }
}

const cancelComment = () => {
  showTopLevelForm.value = false
  replyToId.value = null
  newComment.value = { subject: '', content: '' }
}

const changePage = (page) => {
  currentPage.value = page
  loadComments()
}

const scrollToComment = (commentId) => {
  const el = document.querySelector(`[data-comment-id="${commentId}"]`)
  if (el) {
    el.scrollIntoView({ behavior: 'smooth', block: 'center' })
    el.classList.add('ring-2', 'ring-blue-400', 'ring-offset-2', 'rounded-lg')
    setTimeout(() => {
      el.classList.remove('ring-2', 'ring-blue-400', 'ring-offset-2')
    }, 3000)
  }
}

onMounted(() => {
  loadData()
  loadComments()
})

watch(flatStyle, (newVal) => {
  processedComments.value = processComments(comments.value, newVal)
})

// SEO
useSeoHead({
  title: computed(() =>
    linkDetails.value
      ? t('definitionLinkDiscussion.seoTitle', {
          w1: linkDetails.value.def1_word,
          w2: linkDetails.value.def2_word,
        })
      : t('definitionLinkDiscussion.title')
  ),
  description: computed(() => t('definitionLinkDiscussion.seoDesc')),
})
</script>

<style scoped>
.prose :deep(p) {
  margin-top: 0.5rem;
  margin-bottom: 0.5rem;
}
</style>
