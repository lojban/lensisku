<template>
  <div>
    <article v-if="valsi" class="space-y-3" itemscope itemtype="https://schema.org/DefinedTerm">
      <PageHeader title-as="h1" :title-attrs="{ itemprop: 'name' }">
        <template #icon>
          <EntryIcon class="h-7 w-7 shrink-0 sm:h-8 sm:w-8" aria-hidden="true" />
        </template>
        <template #title>{{ valsi.word }}</template>
        <template #title-after>
          <AudioPlayer
            v-if="definitions.length > 0 && definitions[0].sound_url"
            :url="definitions[0].sound_url"
            :valsi-id-or-word="String(valsi.valsiid)"
            class="shrink-0"
          />
        </template>
        <template #meta>
          <span v-if="sourceLanguage" class="text-sm font-medium">{{ sourceLanguage }}</span>
          <span
            class="inline-flex shrink-0 items-center rounded-full px-2.5 py-1 text-xs font-medium sm:px-3 sm:text-sm"
            :class="getTypeClass(valsi.type_name)"
          >
            {{ tm('wordTypes')[valsi.type_name] }}
          </span>
          <div
            v-if="valsi.canonical_word"
            class="flex min-w-0 max-w-full flex-wrap items-center gap-x-1.5 gap-y-0.5 text-sm text-gray-700"
          >
            <span class="shrink-0 font-medium text-gray-800">{{
              t('entryPage.canonicalFormLabel')
            }}</span>
            <RouterLink
              :to="{
                path: `/valsi/${valsi.canonical_word.replace(/ /g, '_')}`,
                query: { langid: valsi.source_langid },
              }"
              class="cursor-pointer text-nav-link transition-colors duration-200 hover:text-blue-800 hover:underline"
            >
              {{ valsi.canonical_word }}
            </RouterLink>
          </div>
          <div
            v-if="valsi.decomposition"
            class="flex min-w-0 max-w-full flex-wrap items-center gap-x-1.5 gap-y-0.5 text-sm text-gray-700"
          >
            <span class="shrink-0 font-medium text-gray-800">{{
              t('entryPage.decompositionLabel')
            }}</span>
            <span class="flex min-w-0 flex-wrap items-center gap-x-1">
              <template v-for="(word, index) in valsi.decomposition" :key="word">
                <RouterLink
                  :to="{
                    path: `/valsi/${word.replace(/ /g, '_')}`,
                    query: { langid: valsi.source_langid },
                  }"
                  class="cursor-pointer text-nav-link transition-colors duration-200 hover:text-blue-800 hover:underline"
                >
                  {{ word }}
                </RouterLink>
                <span v-if="Number(index) < valsi.decomposition.length - 1" class="text-gray-500"
                  >+</span
                >
              </template>
            </span>
          </div>
        </template>
      </PageHeader>
      <!-- Discussion Section -->
      <div class="flex flex-wrap gap-2 w-full lg:w-auto justify-center">
        <RouterLink :to="`/comments?valsi_id=${valsi.valsiid}`" class="ui-btn--neutral-slate">
          <MessagesSquare class="h-4 w-4" />
          <span
            v-if="(valsi.comment_count ?? 0) > 0"
            class="text-xs font-medium bg-white/40 px-1.5 rounded-md border border-white/30"
          >
            {{ valsi.comment_count }}
          </span>
          <span>{{ t('entryPage.discussEntry') }}</span>
        </RouterLink>
        <SubscriptionControls :valsi-id="valsi.valsiid" :auth="auth" />
      </div>
      <!-- Definitions Section -->
      <div class="space-y-4">
        <h3 class="text-xl font-semibold text-gray-700 flex items-center gap-2">
          <span>{{ t('entryPage.definitions') }}</span>
          <span class="text-sm font-normal text-gray-500">({{ definitions.length }})</span>
        </h3>

        <div v-if="auth.state.isLoggedIn" class="flex flex-wrap gap-3">
          <IconButton
            :label="t('entryPage.addDefinition')"
            button-classes="ui-btn--create"
            @click="router.push(`/valsi/add?word=${encodeURIComponent(valsi.word)}`)"
          />
        </div>

        <div class="space-y-4">
          <DefinitionCard
            v-for="def in definitions"
            :key="def.definitionid"
            :definition="def"
            :languages="languages"
            :disable-discussion-button="true"
            :show-score="props.showScores"
            :show-comment-button="false"
            :show-word-type="false"
            :show-audio="false"
            :show-vote-buttons="true"
            :definition-id="def.definitionid"
            :show-definition-number="true"
            :collections="collections"
            @refresh-definitions="fetchDefinitionsDetails"
          />
        </div>
        <!-- No Definitions State -->
        <div
          v-if="definitions.length === 0"
          class="text-center py-8 bg-gray-50 rounded-lg text-gray-600"
        >
          {{ t('entryPage.noDefinitions') }}
        </div>
      </div>
      <!-- Definitions of attested forms sharing an expansion or canonical spelling -->
      <section v-if="relatedForms.length" class="space-y-4 pt-4 border-t">
        <h3 class="text-xl font-semibold text-gray-700">{{ t('entryPage.relatedForms') }}</h3>
        <div v-for="group in relatedForms" :key="group.valsiid" class="space-y-3">
          <h4 class="text-lg font-semibold">
            <RouterLink
              :to="`/valsi/${encodeURIComponent(group.word.replace(/ /g, '_'))}`"
              class="text-nav-link hover:underline"
            >
              {{ group.word }}
            </RouterLink>
          </h4>
          <DefinitionCard
            v-for="def in group.definitions"
            :key="def.definitionid"
            :definition="def"
            :languages="languages"
            :disable-discussion-button="true"
            :show-score="props.showScores"
            :show-comment-button="false"
            :show-word-type="false"
            :show-audio="false"
            :show-vote-buttons="true"
            :definition-id="def.definitionid"
            :show-definition-number="true"
            :collections="collections"
            @refresh-definitions="fetchDefinitionsDetails"
          />
        </div>
      </section>
      <!-- Translations Section -->
      <div v-if="translations.length > 0" class="space-y-4 pt-4 border-t">
        <h3 class="text-xl font-semibold text-gray-700 flex items-center gap-2">
          <span>{{ t('entryPage.translationsLabel') }}</span>
          <span class="text-sm font-normal text-gray-500">({{ translations.length }})</span>
        </h3>

        <div class="space-y-4">
          <div
            v-for="trans in translations"
            :key="trans.definitionid"
            class="p-3 bg-gray-50 rounded-lg border"
          >
            <div class="flex justify-between items-start">
              <div>
                <RouterLink
                  :to="`/valsi/${encodeURIComponent(trans.valsiword.replace(/ /g, '_'))}?highlight_definition_id=${trans.definitionid}`"
                  class="font-bold text-blue-600 hover:underline"
                >
                  {{ trans.valsiword }}
                </RouterLink>
                <span class="text-gray-500 text-sm ml-2">({{ trans.lang_name }})</span>
                <div class="mt-1 text-gray-800">{{ trans.definition }}</div>

                <div class="mt-2 flex items-center space-x-3">
                  <RouterLink
                    :to="`/definition_link/${trans.link_id}/discussion`"
                    class="flex items-center gap-1 rounded bg-blue-50 px-2 py-1 text-xs font-bold text-blue-500 transition-colors hover:text-blue-700"
                  >
                    <MessagesSquare class="h-3 w-3 shrink-0" />
                    {{ t('definitionLinkDiscussion.discussion') }}
                  </RouterLink>
                </div>
              </div>
              <Button
                v-if="auth.state.isLoggedIn"
                variant="neutral"
                class="text-red-500 hover:text-red-700 p-1"
                :title="t('entryPage.unlinkTranslation')"
                @click="unlinkTranslation(trans)"
              >
                <Trash2 class="h-4 w-4" />
              </Button>
            </div>
          </div>
        </div>
      </div>
    </article>
    <PageSkeleton v-else-if="isLoading" layout="entry" :rows="2" />
  </div>
</template>

<script setup lang="ts">
import PageSkeleton from '@/components/skeletons/PageSkeleton.vue'
import { MessagesSquare, Trash2 } from '@lucide/vue'
import { ref, onMounted, watch, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { getTypeClass } from '@/utils/wordTypeUtils'

import {
  getValsiDefinitions,
  getValsiDetails,
  getLanguages,
  getDefinitionTranslations,
  unlinkDefinitions,
} from '@/api'
import AudioPlayer from '@/components/AudioPlayer.vue'
import DefinitionCard from '@/components/DefinitionCard.vue'
import PageHeader from '@/components/layout/PageHeader.vue'
import { Button, EntryIcon, IconButton } from '@packages/ui'
import SubscriptionControls from '@/components/SubscriptionControls.vue'
import { useAuth } from '@/composables/useAuth'
import { useCollectionsCache } from '@/composables/useCollectionsCache'
import { useError } from '@/composables/useError'
import { useSeoHead } from '@/composables/useSeoHead'
import { paramStr, queryStr } from '@/utils/routeQuery'

const route = useRoute()

const props = defineProps({
  isPreferred: {
    type: Boolean,
    default: false,
  },
  onRefresh: {
    type: Function,
    default: () => {},
  },
  showScores: {
    type: Boolean,
    default: true,
  },
})

const router = useRouter()
const auth = useAuth()
const { t, tm } = useI18n()
const languages = ref([])

const { collections, preload: preloadCollections } = useCollectionsCache()

const valsi = ref(null)
const definitions = ref([])
const relatedForms = ref([])
const isLoading = ref(true)
const { showError, clearError } = useError()

const sourceLanguage = computed(() => {
  if (!valsi.value || valsi.value.source_langid === 1) return ''
  const language = languages.value.find((lang) => lang.id === valsi.value.source_langid)
  return language?.real_name || language?.english_name || language?.tag
})

const entryTitle = computed(() => valsi.value?.word || t('entryPage.entry'))
const entryDescription = computed(() => {
  const v = valsi.value
  if (!v) return ''
  if (v.source_langid !== 1) return [v.word, sourceLanguage.value].filter(Boolean).join(' — ')
  const typeLabel = tm('wordTypes')[v.type_name]
  return t('entryPage.metaDescription', { word: v.word, type: typeLabel })
})
const entryPathWithoutLocale = computed(() => {
  const word = valsi.value?.canonical_word || valsi.value?.word || paramStr(route.params.id)
  if (!word) return route.path.replace(/^\/(en|jbo|ru|ja|zh)/, '') || '/valsi'
  const source = valsi.value?.source_langid
  const suffix = source && source !== 1 ? '?source_langid=' + source : ''
  return '/valsi/' + encodeURIComponent(String(word).replace(/ /g, '_')) + suffix
})

useSeoHead({
  title: entryTitle,
  description: entryDescription,
  canonical: entryPathWithoutLocale,
  pathWithoutLocale: entryPathWithoutLocale,
})

let requestId = 0
const highlightedDefinitionId = computed(() => queryStr(route.query.highlight_definition_id))
const sourceId = computed(() => queryStr(route.query.source_langid))

const fetchDefinitionsDetails = async () => {
  const current = ++requestId
  const params = {
    highlight_definition_id: highlightedDefinitionId.value || undefined,
    source_langid: sourceId.value || undefined,
  }
  isLoading.value = true
  clearError()

  try {
    const valsiId = paramStr(route.params.id)
    const [valsiRes, defsRes] = await Promise.all([
      getValsiDetails(valsiId, params),
      getValsiDefinitions(valsiId, params),
    ])

    if (current !== requestId) return
    const entry = valsiRes.data.valsi
    if (
      !defsRes.data.every((def) => def.valsiid === entry.valsiid) ||
      (params.source_langid && entry.source_langid !== Number(params.source_langid)) ||
      (params.highlight_definition_id &&
        !defsRes.data.some((def) => def.definitionid === Number(params.highlight_definition_id)))
    ) {
      throw new Error()
    }
    valsi.value = entry
    definitions.value = defsRes.data.map((def) => ({ ...def, source_langid: entry.source_langid }))
    scrollToDefinition(current)
    const related = valsiRes.data.valsi.related_forms || []
    const relatedResults = await Promise.allSettled(
      related.map(async (form) => ({
        ...form,
        definitions: (await getValsiDefinitions(form.valsiid)).data,
      }))
    )
    if (current !== requestId) return
    relatedForms.value = relatedResults.flatMap((result) =>
      result.status === 'fulfilled' && result.value.definitions.length ? [result.value] : []
    )
  } catch (e) {
    if (current !== requestId) return
    valsi.value = null
    definitions.value = []
    if (e.response?.status === 404 && !params.highlight_definition_id && !params.source_langid) {
      router.push({
        path: '/valsi/add',
        query: {
          word: paramStr(route.params.id),
          langid: route.query.langid,
          username: route.query.username,
        },
      })
      return
    }
    showError(t('entryPage.loadError'))
    console.error('Error fetching valsi details:', e)
  } finally {
    if (current === requestId) isLoading.value = false
  }
}

watch([() => route.params.id, highlightedDefinitionId, sourceId], () => {
  valsi.value = null
  definitions.value = []
  relatedForms.value = []
  void fetchDefinitionsDetails()
})

const scrollToDefinition = (current: number) => {
  const definitionId = highlightedDefinitionId.value
  if (/^[0-9]+$/.test(definitionId)) {
    setTimeout(() => {
      if (current !== requestId) return
      const element = document.querySelector(`[data-definition-id="${definitionId}"]`)
      if (element) {
        element.scrollIntoView({ behavior: 'smooth', block: 'center' })
        element.classList.add('highlight-definition')
        setTimeout(() => element.classList.remove('highlight-definition'), 5800)
      }
    }, 100)
  }
}

onMounted(async () => {
  // Collections are shared/preloaded app-wide; don't block the entry on them.
  if (auth.state.isLoggedIn) {
    void preloadCollections()
  }
  await fetchDefinitionsDetails()
  const langsResponse = await getLanguages()
  languages.value = langsResponse.data
})

const translations = ref([])

const fetchTranslations = async () => {
  // Only fetch translations for phrases
  if (valsi.value?.type_name !== 'phrase') {
    translations.value = []
    return
  }

  if (definitions.value.length > 0) {
    const loadedDefinitions = definitions.value
    const allTranslations = []
    for (const def of definitions.value) {
      try {
        const res = await getDefinitionTranslations(def.definitionid)
        if (res.data && res.data.length > 0) {
          allTranslations.push(...res.data.map((t) => ({ ...t, source_def_id: def.definitionid })))
        }
      } catch (e) {
        console.error('Error fetching translations for def', def.definitionid, e)
      }
    }
    if (loadedDefinitions !== definitions.value) return
    // Deduplicate by definitionid
    translations.value = Array.from(
      new Map(allTranslations.map((item) => [item.definitionid, item])).values()
    )
  }
}

const unlinkTranslation = async (translation) => {
  if (!confirm(t('entryPage.confirmUnlink'))) return

  try {
    await unlinkDefinitions(translation.source_def_id, translation.definitionid)
    await fetchTranslations()
  } catch (e) {
    console.error('Error unlinking definition:', e)
    showError(t('entryPage.unlinkError'))
  }
}

watch(definitions, async (newDefs) => {
  if (newDefs.length > 0) {
    await fetchTranslations()
  } else {
    translations.value = []
  }
})
</script>

<style scoped>
/* Make sure MathJax content is properly contained */
:deep(.mathjax-content) {
  overflow-x: auto;
  min-height: 1em;
}

/* Improve MathJax display */
:deep(.MathJax) {
  margin: 0.5em 0;
}

:deep(.MathJax_Display) {
  margin: 1em 0;
}

@keyframes highlight-definition {
  0%,
  95% {
    @apply outline outline-orange-600 outline-2 bg-orange-50 border-orange-600;
  }

  100% {
    background-color: transparent;
    box-shadow: none;
  }
}

.highlight-definition {
  animation: highlight-definition 5.8s ease-out;
}
</style>
