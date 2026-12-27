<template>
  <div class="semantic-graph-root flex min-w-0 w-full flex-col gap-2 p-2 sm:p-3">
    <div class="flex items-center justify-between gap-2">
      <h1 class="text-lg font-semibold leading-tight text-gray-900 sm:text-xl">
        {{ t('semanticGraph.title') }}
      </h1>
      <div
        class="flex shrink-0 items-center gap-1"
        role="group"
        :aria-label="t('semanticGraph.ioGroupLabel')"
      >
        <button
          class="map-button"
          :disabled="!totalNodes"
          :title="t('semanticGraph.export')"
          :aria-label="t('semanticGraph.export')"
          @click="exportGraphFile"
        >
          <ExportIcon :size="18" /><span class="hidden sm:inline">{{
            t('semanticGraph.export')
          }}</span>
        </button>
        <button
          class="map-button"
          :disabled="!cyReady"
          :title="t('semanticGraph.import')"
          :aria-label="t('semanticGraph.import')"
          @click="triggerImport"
        >
          <ImportIcon :size="18" /><span class="hidden sm:inline">{{
            t('semanticGraph.import')
          }}</span>
        </button>
        <FileInput
          ref="importInputRef"
          accept="application/json,.json"
          class="hidden"
          @change="onImportFile"
        />
      </div>
    </div>
    <form class="flex items-center gap-1.5" @submit.prevent="onSearchEnter">
      <div class="min-w-0 flex-1">
        <Input
          id="semantic-graph-search"
          v-model="searchQuery"
          type="search"
          data-live-search
          class="input-field sg-search-input w-full min-w-0"
          :placeholder="t('semanticGraph.anchorPlaceholder')"
          :aria-label="t('semanticGraph.anchorPlaceholder')"
          autocomplete="off"
        />
      </div>
      <button
        type="button"
        class="map-button"
        :disabled="isResetDisabled"
        :aria-label="t('semanticGraph.reset')"
        :title="t('semanticGraph.reset')"
        @click="onResetClick"
      >
        <RotateCcw :size="17" />
      </button>
      <button
        type="button"
        class="map-button"
        aria-controls="graph-options"
        :aria-expanded="optionsOpen"
        :aria-label="t(optionsOpen ? 'filters.collapse' : 'filters.expand')"
        :title="t(optionsOpen ? 'filters.collapse' : 'filters.expand')"
        @click="optionsOpen = !optionsOpen"
      >
        <SlidersHorizontal :size="18" />
      </button>
    </form>
    <section v-show="optionsOpen" id="graph-options" class="space-y-2">
      <CombinedFilters
        v-model="combinedFiltersModel"
        v-model:graph-build-params="graphBuildParams"
        :languages="languages"
        languages-in-expanded-panel
        :show-collection-filter="false"
        :semantic-graph-max-nodes="GRAPH_METRICS_MAX"
        class="w-full"
      />
      <Button variant="read" class="w-full !min-h-10" :disabled="!cyReady" @click="onSearchEnter">{{
        t('semanticGraph.build')
      }}</Button>
    </section>
    <div
      class="graph-frame relative flex flex-col overflow-hidden rounded-xl border border-slate-200 bg-slate-50"
    >
      <div class="relative min-h-0 flex-1">
        <div
          ref="cyContainerRef"
          tabindex="0"
          role="group"
          :aria-label="t('semanticGraph.title')"
          aria-describedby="graph-hint"
          class="cy-shell absolute inset-0 focus-visible:outline focus-visible:-outline-offset-2 focus-visible:outline-blue-500"
          @keydown="graphKey"
        />
        <div
          v-if="graphLoading"
          class="absolute inset-0 flex items-center justify-center bg-white/50"
          role="status"
          :aria-label="t('semanticGraph.loading')"
        >
          <LoadingSpinner variant="inline" />
        </div>
        <div
          v-else-if="graphError || !totalNodes"
          class="absolute inset-x-3 top-3 rounded-lg bg-white p-3 text-center text-sm shadow-sm"
          :class="graphError ? 'text-red-700' : 'text-slate-600'"
          :role="graphError ? 'alert' : 'status'"
        >
          {{ graphError || t('semanticGraph.empty') }}
        </div>
      </div>
      <div
        class="flex items-center justify-between gap-1 border-t border-slate-200 bg-white px-2 py-1"
      >
        <span class="min-w-0 text-xs tabular-nums text-slate-600">{{
          t('semanticGraph.nodes', { visible: visibleNodes, total: totalNodes })
        }}</span>
        <div class="flex shrink-0 gap-1">
          <button
            v-for="tool in zoomTools"
            :key="tool.label"
            class="map-button"
            :title="t(tool.label)"
            :aria-label="t(tool.label)"
            :disabled="
              !totalNodes ||
              (tool.factor < 1 && tool.factor > 0 && atMin) ||
              (tool.factor > 1 && atMax)
            "
            @click="changeZoom(tool.factor)"
          >
            <component :is="tool.icon" :size="18" />
          </button>
        </div>
      </div>
    </div>
    <p id="graph-hint" class="text-xs leading-snug text-slate-600">
      {{ t('semanticGraph.description') }}
    </p>
    <ModalComponent :show="!!previewDef" :title="previewModalTitle" @close="previewDef = null">
      <p v-if="previewDef?.type_name" class="mb-2 text-xs text-gray-500">
        {{ previewDef.type_name }}
      </p>

      <div class="text-sm prose prose-sm max-w-none text-gray-700">
        <LazyMathJax :content="previewDef?.definition ?? ''" />
      </div>
      <a
        v-if="previewEntryHref"
        class="mt-4 inline-flex text-sm font-medium text-nav-link underline"
        :href="previewEntryHref"
        target="_blank"
        rel="noopener noreferrer"
      >
        {{ t('semanticGraph.openEntry') }}
      </a>
    </ModalComponent>
  </div>
</template>

<script setup lang="ts">
import LoadingSpinner from '@/components/LoadingSpinner.vue'
import { blurLiveSearchAfterResults } from '@/utils/liveSearchBlur'
import { Button, FileInput, Input, ExportIcon, ImportIcon } from '@packages/ui'
import { graphLevels, frameGraph, edgeLevels } from '@/utils/graphDetail'
import { RotateCcw, Plus, Minus, Maximize2, SlidersHorizontal } from '@lucide/vue'
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import type { Core, ElementDefinition, LayoutOptions } from 'cytoscape'

import CombinedFilters, { type SemanticGraphBuildParams } from '@/components/CombinedFilters.vue'
import LazyMathJax from '@/components/LazyMathJax.vue'
import ModalComponent from '@/components/ModalComponent.vue'
import { fetchSemanticGraph, getDefinition, getLanguages } from '@/api'
import { useSeoHead } from '@/composables/useSeoHead'
import { normalizeSearchQuery } from '@/utils/searchQueryUtils'
import {
  combinedFiltersFromQuery,
  combinedFiltersToQuery,
  compactQuery,
  wordTypesToQueryParam,
} from '@/utils/routeQuery'
import type { SupportedLocale } from '@/router'

const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()

/** Must match server `SEMANTIC_GRAPH_MAX_LIMIT` (anchor fetch pool cap). */
const GRAPH_METRICS_MAX = 200

type SemanticGraphApiPayload = {
  nodes: Array<{
    id: string
    definitionid: number
    label: string
    word: string
    query_similarity?: number | null
  }>
  edges: Array<{ source: string; target: string; similarity: number }>
}

useSeoHead({
  title: computed(() => t('semanticGraph.title')),
  pathWithoutLocale: '/semantic-graph',
})

function querySearchToString(q: unknown): string {
  if (typeof q === 'string') return q
  if (Array.isArray(q) && q.length > 0 && typeof q[0] === 'string') return q[0]
  return ''
}

const searchQuery = ref(normalizeSearchQuery(querySearchToString(route.query.search)) as string)
const languages = ref<
  Array<{ id: number; real_name: string; english_name: string; tag: string; lojban_name?: string }>
>([])

const urlFilters = combinedFiltersFromQuery(route.query)
const combinedFiltersModel = ref({
  ...urlFilters,
  isSemantic: querySearchToString(route.query.mode) !== 'dictionary',
})

const graphBuildParams = ref<SemanticGraphBuildParams>({
  minVote: 1,
  graphLimit: GRAPH_METRICS_MAX,
  kNeighbors: 6,
  minPairwiseSim: 0.15,
})

const cyContainerRef = ref<HTMLDivElement | null>(null)
const importInputRef = ref<{ input: HTMLInputElement | null } | null>(null)
const cyReady = ref(false)
let cy: Core | null = null

const graphLoading = ref(true)
const graphError = ref<string | null>(null)

const graphMode = ref<'preview' | 'anchor'>('preview')
const optionsOpen = ref(false)
const totalNodes = ref(0)
const visibleNodes = ref(0)
const atMin = ref(true)
const atMax = ref(false)
const zoomTools = [
  { factor: 1 / 1.5, icon: Minus, label: 'semanticGraph.zoomOut' },
  { factor: 0, icon: Maximize2, label: 'semanticGraph.fit' },
  { factor: 1.5, icon: Plus, label: 'semanticGraph.zoomIn' },
]
let request: AbortController | undefined
let levels: ReturnType<typeof graphLevels> = []
let frame = 0
let resizeObserver: ResizeObserver | undefined
let disposed = false
let linkZoom: number[] = []
let paintedZoom = 0
const paintedKinds = new Map<string, number>()
let previewSeq = 0

function paintLevel(core: Core) {
  const z = core.zoom()
  atMin.value = z <= core.minZoom() + 0.00001
  atMax.value = z >= core.maxZoom() - 0.00001
  const { x, y } = core.pan()
  const w = core.width(),
    h = core.height()
  let count = 0
  core.batch(() => {
    for (const p of levels) {
      const px = x + p.x * z,
        py = y + p.y * z
      const inside = px >= 8 && py >= 8 && px <= w - 8 && py <= h - 8
      const label =
        z >= p.labelAt && Math.min(px, w - px) >= p.width / 2 + 2 && Math.min(py, h - py) >= 17
      const kind = z < p.dotAt ? 0 : label ? 2 : 1
      if (inside && kind) count++
      if (paintedKinds.get(p.id) === kind && (z === paintedZoom || !kind)) continue
      paintedKinds.set(p.id, kind)
      const node = core.getElementById(p.id)
      // Keep true edge endpoints in the background without making suppressed
      // nodes selectable or drawing a link between unrelated representatives.
      if (!kind) {
        node.style({ opacity: 0, events: 'no', width: 1, height: 1, 'border-width': 0 })
        continue
      }
      const anchor = node.data('isAnchor') === 'yes'
      node.style({
        opacity: 1,
        events: 'yes',
        'corner-radius': 10 / z,
        width: (label ? p.width : 14) / z,
        height: (label ? 30 : 14) / z,
        shape: label ? 'round-rectangle' : 'ellipse',
        'text-opacity': label ? 1 : 0,
        'font-size': (anchor ? 14 : 12) / z,
        'text-max-width': (p.width - 14) / z,
        'border-width': (anchor ? 2 : 1.4) / z,
        'background-color': anchor ? '#0f766e' : label ? '#ffffff' : node.data('bgColor'),
        'border-color': anchor ? '#115e59' : node.data('borderColor'),
        color: anchor ? '#ffffff' : '#172534',
      })
    }
    if (z !== paintedZoom) {
      core.edges().forEach((edge, i) => {
        const threshold = linkZoom[i]
        if (z < threshold) {
          if (!paintedZoom || paintedZoom >= threshold) edge.style('display', 'none')
          return
        }
        edge.style({
          display: 'element',
          width: (edge.data('isAnchorEdge') === 'yes' ? 1.7 : 1.15) / z,
        })
      })
    }
    paintedZoom = z
  })
  visibleNodes.value = count
}

function schedulePaint() {
  if (frame) return
  frame = requestAnimationFrame(() => {
    frame = 0
    if (cy && levels.length) paintLevel(cy)
  })
}

function fitMap(core: Core, initial = false) {
  const bounds = frameGraph(levels, core.width(), core.height())
  core.minZoom(bounds.zoom)
  const center = levels.find((p) => core.getElementById(p.id).data('isAnchor') === 'yes')
  const factor = initial && levels.length > 20 ? 1.55 : 1
  const zoom = bounds.zoom * factor
  const pan = { x: core.width() / 2, y: core.height() / 2 }
  pan.x -= center && initial ? center.x * zoom : (pan.x - bounds.pan.x) * factor
  pan.y -= center && initial ? center.y * zoom : (pan.y - bounds.pan.y) * factor
  core.viewport({ zoom, pan })
  schedulePaint()
}

function changeZoom(factor: number) {
  if (!cy || !levels.length) return
  if (!factor) {
    fitMap(cy)
    return
  }
  cy.zoom({
    level: Math.max(cy.minZoom(), Math.min(cy.maxZoom(), cy.zoom() * factor)),
    renderedPosition: { x: cy.width() / 2, y: cy.height() / 2 },
  })
}

function graphKey(e: KeyboardEvent) {
  if (!cy || e.metaKey || e.ctrlKey || e.altKey) return
  switch (e.key) {
    case '+':
    case '=':
      changeZoom(1.5)
      break
    case '-':
      changeZoom(1 / 1.5)
      break
    case '0':
    case 'Home':
      changeZoom(0)
      break
    case 'ArrowRight':
      cy.panBy({ x: -48, y: 0 })
      break
    case 'ArrowLeft':
      cy.panBy({ x: 48, y: 0 })
      break
    case 'ArrowDown':
      cy.panBy({ x: 0, y: -48 })
      break
    case 'ArrowUp':
      cy.panBy({ x: 0, y: 48 })
      break
    default:
      return
  }
  e.preventDefault()
}

function prepareMap(core: Core) {
  const ctx = document.createElement('canvas').getContext('2d')
  paintedKinds.clear()
  paintedZoom = 0
  const points = core.nodes().map((n) => {
    const anchor = n.data('isAnchor') === 'yes'
    if (ctx) ctx.font = anchor ? 'bold 14px sans-serif' : '600 12px sans-serif'
    const width = Math.min(
      142,
      Math.max(46, Math.ceil(ctx?.measureText(String(n.data('label'))).width ?? 72) + 24)
    )
    return { id: n.id(), x: n.position('x'), y: n.position('y'), width }
  })
  const anchor = core.nodes('[isAnchor = "yes"]').first().id() ?? null
  levels = graphLevels(points, anchor)
  linkZoom = edgeLevels(
    levels,
    core.edges().map((e) => ({
      source: e.source().id(),
      target: e.target().id(),
      similarity: Number(e.data('similarity')) || 0,
    }))
  )
  totalNodes.value = levels.length
  visibleNodes.value = 0
  if (!levels.length) return
  fitMap(core, true)
  paintLevel(core)
}

async function loadGraph() {
  if (!cy) return
  const q = normalizeSearchQuery(searchQuery.value).trim()
  request?.abort()
  previewSeq++
  previewDef.value = null
  const current = new AbortController()
  request = current
  graphError.value = null
  graphLoading.value = true
  try {
    const res = await fetchSemanticGraph(buildGraphParams({ preview: !q }), current.signal)
    if (current.signal.aborted || !cy) return
    graphMode.value = q ? 'anchor' : 'preview'
    renderGraph(res.data, q)
    if (q) void blurLiveSearchAfterResults(q)
  } catch (e: unknown) {
    if (current.signal.aborted) return
    const err = e as { response?: { status?: number } }
    graphError.value = t(
      err.response?.status === 503 ? 'semanticGraph.errorDisabled' : 'semanticGraph.errorLoad'
    )
  } finally {
    if (request === current) graphLoading.value = false
  }
}

type PreviewDefinition = {
  valsiword?: string
  word?: string
  type_name?: string
  definition?: string
  langid?: number
}

const previewDef = ref<PreviewDefinition | null>(null)

const previewModalTitle = computed(() => {
  const d = previewDef.value
  if (!d) return ''
  return (d.valsiword ?? d.word ?? '').trim()
})

const previewEntryHref = computed(() => {
  const d = previewDef.value
  if (!d) return ''
  const w = (d.valsiword ?? d.word ?? '').replace(/ /g, '_')
  if (!w) return ''
  const langid = d.langid
  return router.resolve({
    name: `Entry-${locale.value as SupportedLocale}`,
    params: { id: w },
    ...(langid != null ? { query: { langid: String(langid) } } : {}),
  }).href
})

function buildGraphParams(opts?: { preview?: boolean }): Record<string, unknown> {
  const f = combinedFiltersModel.value
  const preview = opts?.preview === true
  const g = graphBuildParams.value
  const params: Record<string, unknown> = {
    min_vote: g.minVote,
    limit: Math.max(1, Math.min(GRAPH_METRICS_MAX, g.graphLimit)),
    k_neighbors: g.kNeighbors,
    min_similarity: g.minPairwiseSim,
  }
  if (preview) {
    params.preview = true
  } else {
    params.search = normalizeSearchQuery(searchQuery.value).trim()
  }
  if (f.selectedLanguages?.length) {
    params.languages = f.selectedLanguages.join(',')
  }
  if (f.selmaho) params.selmaho = f.selmaho
  if (f.usernames?.length) params.username = f.usernames.join(',')
  if (f.excludeUsernames?.length) params.exclude_usernames = f.excludeUsernames.join(',')
  const wordTypes = wordTypesToQueryParam(f.word_type)
  if (wordTypes) params.word_type = wordTypes
  if (f.source_langid && f.source_langid !== 1) {
    params.source_langid = f.source_langid
  }
  if (f.searchInPhrases === false) {
    params.search_in_phrases = false
  }
  if (!preview && f.isSemantic === false) {
    params.semantic = false
  }
  return params
}

const SEARCH_DEBOUNCE_MS = 450

let searchDebounceTimer: ReturnType<typeof setTimeout> | null = null

function cancelSearchDebounce() {
  if (searchDebounceTimer != null) {
    clearTimeout(searchDebounceTimer)
    searchDebounceTimer = null
  }
}

function scheduleSearchBuild() {
  cancelSearchDebounce()
  searchDebounceTimer = setTimeout(() => {
    searchDebounceTimer = null
    void loadGraph()
    syncSearchQueryToRoute()
  }, SEARCH_DEBOUNCE_MS)
}

function syncSearchQueryToRoute() {
  const q = normalizeSearchQuery(searchQuery.value).trim()
  const fromRoute = normalizeSearchQuery(querySearchToString(route.query.search)).trim()
  if (q === fromRoute) return
  const nextQuery = { ...route.query } as Record<string, string | string[] | undefined>
  if (q) nextQuery.search = q
  else delete nextQuery.search
  void router.replace({ path: route.path, query: nextQuery })
}

watch(
  combinedFiltersModel,
  () => {
    const next = compactQuery({
      ...route.query,
      ...combinedFiltersToQuery({
        ...combinedFiltersModel.value,
        selectedCollections: combinedFiltersModel.value.selectedCollections ?? [],
      }),
      mode: combinedFiltersModel.value.isSemantic === false ? 'dictionary' : 'semantic',
    })
    const current = compactQuery({ ...route.query })
    if (JSON.stringify(next) === JSON.stringify(current)) return
    void router.replace({ path: route.path, query: next })
  },
  { deep: true }
)

watch(searchQuery, () => {
  request?.abort()
  scheduleSearchBuild()
})

watch(
  () => normalizeSearchQuery(querySearchToString(route.query.search)).trim(),
  (fromRouteTrimmed) => {
    const localTrimmed = normalizeSearchQuery(searchQuery.value).trim()
    if (fromRouteTrimmed === localTrimmed) return
    searchQuery.value = fromRouteTrimmed
    cancelSearchDebounce()
    scheduleSearchBuild()
  }
)

function onSearchEnter() {
  cancelSearchDebounce()
  optionsOpen.value = false
  void loadGraph()
  syncSearchQueryToRoute()
}

async function onResetClick() {
  searchQuery.value = ''
  await nextTick()
  cancelSearchDebounce()
  syncSearchQueryToRoute()
  await loadGraph()
}

const isResetDisabled = computed(() => graphMode.value === 'preview' && !searchQuery.value.trim())

/** FNV-1a 32-bit — stable, fast hash for palette picking from valsi text. */
function hashString32(s: string): number {
  let h = 2166136261
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i)
    h = Math.imul(h, 16777619)
  }
  return h >>> 0
}

function hslToHex(h: number, s: number, l: number): string {
  const hue = ((h % 360) + 360) % 360
  const sat = Math.max(0, Math.min(100, s)) / 100
  const light = Math.max(0, Math.min(100, l)) / 100
  const c = (1 - Math.abs(2 * light - 1)) * sat
  const hp = hue / 60
  const x = c * (1 - Math.abs((hp % 2) - 1))
  let r1 = 0
  let g1 = 0
  let b1 = 0
  if (hp < 1) {
    r1 = c
    g1 = x
  } else if (hp < 2) {
    r1 = x
    g1 = c
  } else if (hp < 3) {
    g1 = c
    b1 = x
  } else if (hp < 4) {
    g1 = x
    b1 = c
  } else if (hp < 5) {
    r1 = x
    b1 = c
  } else {
    r1 = c
    b1 = x
  }
  const m = light - c / 2
  const r = Math.round((r1 + m) * 255)
  const g = Math.round((g1 + m) * 255)
  const b = Math.round((b1 + m) * 255)
  const hex = (n: number) => n.toString(16).padStart(2, '0')
  return `#${hex(r)}${hex(g)}${hex(b)}`
}

/** Saturated but readable fills; darker borders for separation on light canvas. */
function nodeColorsFromValsiKey(key: string): { bgColor: string; borderColor: string } {
  const k = key.trim().toLowerCase() || '·'
  const h = hashString32(k)
  const hue = h % 360
  const sat = 52 + ((h >>> 8) % 22)
  const light = 54 + ((h >>> 16) % 12)
  const bgColor = hslToHex(hue, sat, light)
  const borderColor = hslToHex(hue, Math.min(88, sat + 10), Math.max(28, light - 22))
  return { bgColor, borderColor }
}

function ensureNodePaletteColors(core: Core) {
  core.nodes().forEach((n) => {
    if (n.data('bgColor')) return
    const key = String(n.data('word') ?? n.data('label') ?? n.data('id') ?? '').trim()
    const { bgColor, borderColor } = nodeColorsFromValsiKey(key || '·')
    n.data('bgColor', bgColor)
    n.data('borderColor', borderColor)
  })
}

/** Exact case-insensitive `word` match wins; otherwise trust backend ordering (first = best). */
function pickAnchorNodeId(
  nodes: SemanticGraphApiPayload['nodes'],
  searchTrim: string
): string | null {
  if (nodes.length === 0) return null
  const q = searchTrim.trim().toLowerCase()
  if (q) {
    for (const n of nodes) {
      const w = (n.word || '').trim().toLowerCase()
      if (w && w === q) return n.id
    }
    for (const n of nodes) {
      const w = (n.word || '').trim().toLowerCase()
      if (w && (w.startsWith(`${q} `) || w.startsWith(`${q}-`))) return n.id
    }
  }
  return nodes[0].id
}

function elementsFromApi(data: SemanticGraphApiPayload, anchorId: string | null) {
  const nodes = data.nodes.map((n) => {
    const valsiKey = (n.word || n.label || n.id || '').trim()
    const displayLabel =
      (n.word || '').trim() || (n.label || '').split(/\s*·\s*/)[0]?.trim() || n.id
    const { bgColor, borderColor } = nodeColorsFromValsiKey(valsiKey)
    const isAnchor = anchorId != null && n.id === anchorId ? 'yes' : 'no'
    return {
      data: {
        id: n.id,
        label: displayLabel,
        definitionid: n.definitionid,
        word: n.word,
        qs: n.query_similarity ?? undefined,
        bgColor,
        borderColor,
        isAnchor,
      },
    }
  })
  const edges = data.edges.map((e, i) => {
    const touchAnchor = anchorId != null && (e.source === anchorId || e.target === anchorId)
    return {
      data: {
        id: `e${i}-${e.source}-${e.target}`,
        source: e.source,
        target: e.target,
        similarity: e.similarity,
        isAnchorEdge: touchAnchor ? 'yes' : 'no',
      },
    }
  })
  return [...nodes, ...edges]
}

function renderGraph(data: SemanticGraphApiPayload, q: string) {
  if (!cy) return
  const anchor = q ? pickAnchorNodeId(data.nodes, q) : null
  levels = []
  cy.elements().remove()
  cy.add(elementsFromApi(data, anchor))
  if (cy.nodes().length > 1) {
    const layout = {
      name: 'fcose',
      quality: 'default',
      randomize: true,
      animate: false,
      fit: false,
      nodeRepulsion: () => 11000,
      idealEdgeLength: (edge: { data: (key: string) => unknown }) =>
        60 + 220 * (1 - Math.max(0, Math.min(1, Number(edge.data('similarity')) || 0))),
      ...(anchor ? { fixedNodeConstraint: [{ nodeId: anchor, position: { x: 0, y: 0 } }] } : {}),
    } as unknown as LayoutOptions
    try {
      cy.layout(layout).run()
    } catch {
      cy.layout({ name: 'grid', fit: false, spacingFactor: 2 }).run()
    }
  }
  prepareMap(cy)
}

async function initCy() {
  const container = cyContainerRef.value
  if (!container) return
  const cytoscape = (await import('cytoscape')).default
  const fcose = (await import('cytoscape-fcose')).default
  if (disposed) return
  cytoscape.use(fcose)

  cy = cytoscape({
    container,
    autoungrabify: true,
    minZoom: 0.001,
    maxZoom: 10,
    userZoomingEnabled: true,
    userPanningEnabled: true,
    style: [
      {
        selector: 'node',
        style: {
          'background-color': 'data(bgColor)',
          'border-color': 'data(borderColor)',
          'border-width': 2,
          shape: 'ellipse',
          label: 'data(label)',
          'font-size': '10px',
          'font-weight': 500,
          'font-family': 'sans-serif',
          'text-valign': 'center',
          'text-wrap': 'ellipsis',
          'text-max-width': '80px',
          color: '#0f172a',
          'text-outline-width': 0,
          'text-outline-color': '#ffffff',
          'text-outline-opacity': 0.95,
          width: 26,
          height: 26,
        },
      },
      {
        selector: 'edge',
        style: {
          'curve-style': 'straight',
          'line-color': '#94a9c2',
          opacity: 0.43,
          width: 'mapData(similarity, 0.15, 1, 1, 4.5)',
        },
      },
      {
        selector: 'edge[isAnchorEdge = "yes"]',
        style: {
          'line-color': '#0d9488',
          opacity: 0.95,
          width: 'mapData(similarity, 0.15, 1, 2.5, 7)',
        },
      },
      {
        selector: 'node:selected',
        style: {
          'border-width': 3,
          'border-color': '#3D6BC4',
          'background-color': '#5789E8',
        },
      },
      {
        selector: 'node[isAnchor = "yes"]',
        style: {
          'font-weight': 700,
          'border-color': '#15803d',
        },
      },
    ],
    elements: [],
  })

  cy.on('zoom pan', schedulePaint)
  let previousWidth = cy.width(),
    previousHeight = cy.height()
  resizeObserver = new ResizeObserver(() => {
    if (!cy || !container.clientWidth || !container.clientHeight) return
    cy.resize()
    const width = cy.width(),
      height = cy.height()
    if (width === previousWidth && height === previousHeight) return
    if (levels.length) {
      if (atMin.value) fitMap(cy)
      else {
        const bounds = frameGraph(levels, width, height)
        cy.minZoom(bounds.zoom)
        cy.panBy({ x: (width - previousWidth) / 2, y: (height - previousHeight) / 2 })
        if (cy.zoom() < bounds.zoom) fitMap(cy)
      }
    }
    previousWidth = width
    previousHeight = height
  })
  resizeObserver.observe(container)

  cy.on('tap', async (evt) => {
    if (!cy) return
    let n = evt.target
    if (n === cy) {
      // A 14px dot gets a larger touch target, resolving overlaps by distance.
      const { x, y } = evt.renderedPosition
      const pan = cy.pan(),
        z = cy.zoom()
      let nearest = 15
      for (const p of levels) {
        if (paintedKinds.get(p.id) !== 1) continue
        const d = Math.hypot(x - pan.x - p.x * z, y - pan.y - p.y * z)
        if (d < nearest) {
          nearest = d
          n = cy.getElementById(p.id)
        }
      }
    }
    if (n === cy || !n.isNode()) return
    const seq = ++previewSeq
    const defId = n.data('definitionid') as number | undefined
    if (defId == null) return
    previewDef.value = { valsiword: n.data('word'), definition: '', langid: undefined }
    try {
      const res = await getDefinition(defId)
      if (seq === previewSeq && previewDef.value) previewDef.value = res.data
    } catch {
      if (seq === previewSeq && previewDef.value) {
        previewDef.value = null
        graphError.value = t('semanticGraph.errorPreview')
      }
    }
  })

  cyReady.value = true
}

function exportGraphFile() {
  if (!cy) return
  const payload = {
    v: 1,
    elements: cy.elements().map((el) => el.json()),
    zoom: cy.zoom(),
    pan: cy.pan(),
  }
  const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' })
  const a = document.createElement('a')
  a.href = URL.createObjectURL(blob)
  a.download = 'semantic-graph.json'
  a.click()
  URL.revokeObjectURL(a.href)
}

function triggerImport() {
  importInputRef.value?.input?.click()
}

function onImportFile(ev: Event) {
  const input = ev.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file || !cy) return
  if (file.size > 8 * 1024 * 1024) {
    graphError.value = t('semanticGraph.errorImport')
    return
  }
  const reader = new FileReader()
  reader.onerror = () => {
    graphError.value = t('semanticGraph.errorImport')
  }
  reader.onload = () => {
    try {
      const parsed = JSON.parse(String(reader.result)) as {
        v?: number
        elements?: ElementDefinition[]
        zoom?: number
        pan?: { x: number; y: number }
      }
      if (!cy) return
      if (parsed.v != null && parsed.v !== 1) throw new TypeError()
      if (
        !Array.isArray(parsed.elements) ||
        !parsed.elements.length ||
        parsed.elements.length > 6400
      )
        throw new TypeError()
      const nodes = parsed.elements.filter((el) => el.data.source == null)
      if (
        !nodes.length ||
        nodes.length > GRAPH_METRICS_MAX ||
        nodes.some(
          (n) =>
            typeof n.data.id !== 'string' ||
            !Number.isFinite(n.position?.x) ||
            !Number.isFinite(n.position?.y)
        )
      )
        throw new TypeError()
      const ids = new Set(nodes.map((n) => n.data.id))
      if (
        ids.size !== nodes.length ||
        parsed.elements.some(
          ({ data }) => data.source != null && (!ids.has(data.source) || !ids.has(data.target))
        )
      )
        throw new TypeError()
      cancelSearchDebounce()
      request?.abort()
      graphError.value = null
      graphLoading.value = false
      graphMode.value = 'preview'
      levels = []
      cy.elements().remove()
      cy.add(parsed.elements.map(({ data, position }) => ({ data, position })))
      ensureNodePaletteColors(cy)
      prepareMap(cy)
      if (
        parsed.zoom &&
        Number.isFinite(parsed.zoom) &&
        parsed.pan &&
        Number.isFinite(parsed.pan.x) &&
        Number.isFinite(parsed.pan.y)
      ) {
        cy.viewport({
          zoom: Math.min(cy.maxZoom(), Math.max(cy.minZoom(), parsed.zoom)),
          pan: parsed.pan,
        })
      }
    } catch {
      graphError.value = t('semanticGraph.errorImport')
    }
  }
  reader.readAsText(file)
}

onMounted(async () => {
  try {
    const langRes = await getLanguages()
    languages.value = langRes.data
  } catch {
    graphError.value = t('semanticGraph.errorLanguages')
  }
  await initCy()
  await loadGraph()
})

onBeforeUnmount(() => {
  disposed = true
  cancelSearchDebounce()
  request?.abort()
  resizeObserver?.disconnect()
  if (frame) cancelAnimationFrame(frame)
  if (cy) {
    cy.destroy()
    cy = null
  }
  cyReady.value = false
})
</script>

<style scoped>
.semantic-graph-root {
  position: relative;
  background: #fff;
}
.graph-frame {
  height: clamp(320px, calc(100dvh - 224px), 960px);
  background:
    radial-gradient(circle, #dce5ef 0.8px, transparent 1px) 0 0/18px 18px,
    #f8fafc;
}
.cy-shell {
  touch-action: none;
}
.map-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-width: 44px;
  min-height: 44px;
  padding: 0 10px;
  border: 1px solid #d5dfe9;
  background: white;
  border-radius: 12px;
  font-size: 13px;
  color: #254461;
}
.map-button:hover:not(:disabled),
.map-button[aria-expanded='true'] {
  background: #e6f4fa;
  color: #035b78;
  border-color: #94cbd9;
}
.map-button:disabled {
  opacity: 0.42;
}
.map-button:focus-visible {
  outline: 2px solid #0284c7;
}
.sg-search-input::-webkit-search-cancel-button,
.sg-search-input::-webkit-search-decoration {
  -webkit-appearance: none;
  appearance: none;
}
</style>
