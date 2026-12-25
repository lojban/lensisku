<template>
  <div class="wiki-article" :class="{ 'min-h-screen': loading }">
    <div class="wiki-article-toolbar max-md:!gap-1">
      <Button
        variant="back"
        class="shrink-0 !px-2"
        :aria-label="t('wiki.back')"
        type="button"
        @click="router.back()"
      >
        <ArrowLeft class="h-5 w-5" />
      </Button>
      <SourceTypeBadge type="wiki" />
      <div
        v-if="article?.is_native || article?.definition_id"
        class="wiki-article-actions ml-auto max-md:!gap-1 max-md:[&>button]:!px-2"
      >
        <Button
          v-if="article.is_native && article.can_edit"
          variant="edit"
          class="inline-flex items-center"
          @click="router.push(`/wiki/${encodedTitle}/edit`)"
        >
          <Pencil class="h-4 w-4" />
          <span class="hidden md:inline">{{ t('wiki.edit') }}</span>
          <span class="sr-only md:hidden">{{ t('wiki.edit') }}</span>
        </Button>
        <Button
          v-if="article.definition_id"
          variant="empty"
          class="inline-flex items-center"
          @click="
            router.push(`/definition/${article.definition_id}/history?wiki=1&title=${encodedTitle}`)
          "
        >
          <History class="h-4 w-4" />
          <span class="hidden md:inline">{{ t('wiki.history') }}</span>
          <span class="sr-only md:hidden">{{ t('wiki.history') }}</span>
        </Button>
        <Button
          v-if="article.definition_id && article.valsiid"
          variant="empty"
          class="inline-flex items-center"
          @click="
            router.push(
              `/comments?valsi_id=${article.valsiid}&definition_id=${article.definition_id}`
            )
          "
        >
          <MessageSquare class="h-4 w-4" />
          <span
            v-if="article.comment_count && article.comment_count > 0"
            class="bg-gray-100 px-1.5 rounded-md border"
          >
            {{ article.comment_count }}
          </span>
          <span class="hidden md:inline">{{ t('wiki.discussions') }}</span>
          <span class="sr-only md:hidden">{{ t('wiki.discussions') }}</span>
        </Button>
        <SubscriptionControls
          v-if="article.is_native && article.valsiid"
          :key="article.valsiid"
          compact
          :valsi-id="article.valsiid"
          :auth="auth"
        />
      </div>
    </div>

    <div
      v-if="auth.state.isLoggedIn && redirectedFrom"
      class="mb-3 rounded border border-blue-100 bg-blue-50 p-3 text-sm text-blue-800"
    >
      {{ t('wiki.redirectedFrom', { title: redirectedFrom }) }}
      <RouterLink
        :to="`/wiki/${encodeURIComponent(redirectedFrom.replace(/ /g, '_'))}/edit`"
        class="ml-1 underline"
      >
        {{ t('wiki.editRedirect') }}
      </RouterLink>
    </div>

    <div>
      <div
        v-if="error && !loading"
        class="rounded border border-red-100 bg-red-50 p-3 text-red-700"
      >
        {{ error }}
      </div>

      <div v-else-if="article" class="wiki-article-card">
        <header class="wiki-article-header">
          <h1 class="wiki-article-title [overflow-wrap:anywhere]">
            {{ article.title }}
          </h1>
          <p v-if="article.last_edited" class="wiki-article-meta">
            {{ t('wiki.lastEdited') }}
            <template v-if="article.username">
              <AuthorLink
                :username="article.username"
                :author-url="article.author_url"
                :link-local="false"
              />
              ·
            </template>
            {{ new Date(article.last_edited).toLocaleString() }}
          </p>
          <a
            v-if="!article.is_native && article.source_url"
            :href="article.source_url"
            target="_blank"
            rel="noopener noreferrer"
            class="wiki-article-meta mt-0.5 block break-words hover:text-blue-600 hover:underline"
          >
            {{ t('wiki.viewOnMediawiki') }}
          </a>
        </header>

        <div
          v-if="article.is_redirect"
          class="mb-2 rounded border border-yellow-100 bg-yellow-50 p-2 text-sm text-yellow-800"
        >
          <template v-if="article.redirect_to">
            <RouterLink
              :to="`/wiki/${encodeURIComponent(article.redirect_to.replace(/ /g, '_'))}`"
              class="underline"
            >
              {{ t('wiki.redirectTo', { title: article.redirect_to }) }}
            </RouterLink>
          </template>
          <template v-else>
            {{ t('wiki.redirectNotice') }}
          </template>
        </div>

        <WikiContent :content="article.markdown" @rendered="scrollToHash" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Button } from '@packages/ui'
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { ArrowLeft, Pencil, History, MessageSquare } from '@lucide/vue'
import { getWikiArticle, getNativeWikiArticle, getWikiByDefinitionId } from '@/api'
import WikiContent from '@/components/WikiContent.vue'
import SourceTypeBadge from '@/components/SourceTypeBadge.vue'
import AuthorLink from '@/components/AuthorLink.vue'
import SubscriptionControls from '@/components/SubscriptionControls.vue'
import { useSeoHead } from '@/composables/useSeoHead'
import { useAuth } from '@/composables/useAuth'

interface WikiArticleDetail {
  page_id: number
  namespace: number
  title: string
  markdown: string
  last_edited: string | null
  is_redirect: boolean
  redirect_to?: string | null
  source_url: string
  is_native?: boolean
  definition_id?: number | null
  valsiid?: number | null
  can_edit?: boolean
  comment_count?: number
  username?: string | null
  author_url?: string | null
}

const props = defineProps<{
  title?: string
  definitionId?: number | string
}>()
const router = useRouter()
const route = useRoute()
const auth = useAuth()
const redirectedFrom = computed(() =>
  typeof route.query.redirect_from === 'string' ? route.query.redirect_from : ''
)
const { t, locale } = useI18n()

const loading = ref(true)
const error = ref<string | null>(null)
const article = ref<WikiArticleDetail | null>(null)
const followedOnce = ref(false)

function scrollToHash() {
  if (!route.hash) return
  const id = decodeURIComponent(route.hash.slice(1))
  document.getElementById(id)?.scrollIntoView()
}

const wikiTitle = computed(
  () => article.value?.title || props.title?.replace(/_/g, ' ') || 'Wiki article'
)
const wikiPathWithoutLocale = computed(() => {
  if (article.value?.title) {
    return `/wiki/${encodeURIComponent(article.value.title.replace(/ /g, '_'))}`
  }
  if (props.definitionId != null && props.definitionId !== '') {
    return `/wiki/id/${props.definitionId}`
  }
  if (props.title) {
    return `/wiki/${encodeURIComponent(props.title.replace(/ /g, '_'))}`
  }
  return '/wiki'
})

useSeoHead({
  title: wikiTitle,
  description: computed(() => {
    const summary = article.value?.markdown
      ?.replace(/<[^>]*>/g, ' ')
      .replace(/\[([^\]]+)\]\([^)]+\)/g, '$1')
      .replace(/[#*_`~]/g, ' ')
      .replace(/\s+/g, ' ')
      .trim()
    return summary || 'Read a Lojban wiki article about the language and its vocabulary.'
  }),
  pathWithoutLocale: wikiPathWithoutLocale,
  canonical: () => `/${locale.value}${wikiPathWithoutLocale.value}`,
})

const encodedTitle = computed(() =>
  encodeURIComponent((article.value?.title || props.title || '').replace(/ /g, '_'))
)

function metadataRedirect(def: {
  metadata?: { is_redirect?: boolean; redirect_to?: string } | null
}): { is_redirect: boolean; redirect_to: string | null } {
  const meta = def.metadata
  if (!meta || typeof meta !== 'object') {
    return { is_redirect: false, redirect_to: null }
  }
  return {
    is_redirect: Boolean(meta.is_redirect),
    redirect_to: typeof meta.redirect_to === 'string' ? meta.redirect_to : null,
  }
}

function isMwImportedWiki(def: {
  metadata?: { source?: string; mw_page_id?: unknown; imported?: boolean } | null
}): boolean {
  const meta = def.metadata
  if (!meta || typeof meta !== 'object') return false
  return meta.source === 'mw.lojban.org' || meta.imported === true || meta.mw_page_id != null
}

async function loadNativeByTitle(title: string): Promise<boolean> {
  try {
    const nativeResp = await getNativeWikiArticle(title)
    const def = nativeResp.data
    if (!def || isMwImportedWiki(def)) return false

    const { is_redirect, redirect_to } = metadataRedirect(def)
    article.value = {
      page_id: def.definitionid,
      namespace: 0,
      title: def.valsiword,
      markdown: def.definition,
      last_edited: def.created_at,
      is_redirect,
      redirect_to,
      source_url: '',
      is_native: true,
      definition_id: def.definitionid,
      valsiid: def.valsiid,
      can_edit: def.can_edit,
      comment_count: def.comment_count,
    }

    if (is_redirect && redirect_to && !followedOnce.value && route.query.redirect !== 'no') {
      followedOnce.value = true
      await router.replace({
        path: `/wiki/${encodeURIComponent(redirect_to.replace(/ /g, '_'))}`,
        query: { redirect_from: def.valsiword },
      })
      return true
    }
    return true
  } catch (e: unknown) {
    const status = (e as { response?: { status?: number } })?.response?.status
    if (status !== 404) {
      console.error('Error loading native wiki:', e)
    }
    return false
  }
}

async function loadByDefinitionId(id: number) {
  loading.value = true
  error.value = null
  article.value = null
  try {
    const resp = await getWikiByDefinitionId(id)
    const page = resp.data
    if (
      page.is_redirect &&
      page.redirect_to &&
      !followedOnce.value &&
      route.query.redirect !== 'no'
    ) {
      followedOnce.value = true
      await router.replace({
        path: `/wiki/${encodeURIComponent(page.redirect_to.replace(/ /g, '_'))}`,
        query: { redirect_from: page.word },
      })
      return
    }
    await router.replace(`/wiki/${encodeURIComponent(page.word.replace(/ /g, '_'))}`)
  } catch (e: unknown) {
    const status = (e as { response?: { status?: number } })?.response?.status
    error.value = status === 404 ? t('wiki.notFound') : t('wiki.loadFailed')
    loading.value = false
  }
}

async function load(title: string) {
  loading.value = true
  error.value = null
  article.value = null

  const foundNative = await loadNativeByTitle(title)
  if (foundNative) {
    loading.value = false
    return
  }

  try {
    const resp = await getWikiArticle(title)
    article.value = resp.data as WikiArticleDetail
  } catch (e: unknown) {
    const status = (e as { response?: { status?: number } })?.response?.status
    error.value = status === 404 ? t('wiki.notFound') : t('wiki.loadFailed')
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  if (props.definitionId != null && props.definitionId !== '') {
    loadByDefinitionId(Number(props.definitionId))
  } else if (props.title) {
    load(props.title.replace(/_/g, ' '))
  }
})

watch(
  () => props.title,
  (newTitle) => {
    if (newTitle) {
      followedOnce.value = Boolean(route.query.redirect_from)
      load(newTitle.replace(/_/g, ' '))
    }
  }
)

watch(
  () => props.definitionId,
  (id) => {
    if (id != null && id !== '') {
      followedOnce.value = Boolean(route.query.redirect_from)
      loadByDefinitionId(Number(id))
    }
  }
)
</script>
