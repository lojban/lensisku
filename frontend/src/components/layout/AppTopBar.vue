<template>
  <header class="app-header-bar">
    <div class="app-header-inner">
      <div class="flex h-12 items-center gap-1 sm:gap-2">
        <nav class="flex shrink-0 items-center">
          <div ref="menu" class="lg:hidden">
            <button
              type="button"
              class="z-20 flex h-12 w-12 cursor-pointer items-center justify-center"
              :aria-controls="menuId"
              :aria-expanded="open"
              :aria-haspopup="dialog ? 'dialog' : undefined"
              :aria-label="t('toggleMenu')"
              :class="
                route.meta.lingoShell
                  ? 'lingo-icon-btn lingo-icon-btn--muted'
                  : 'rounded-md text-gray-600 transition-colors duration-200 hover:bg-gray-100'
              "
              @click.stop="emit('toggle')"
            >
              <X v-if="open" class="h-6 w-6" />
              <Menu v-else class="h-6 w-6" />
            </button>
            <slot name="menu" />
          </div>
          <RouterLink
            v-if="!route.meta.lingoShell"
            class="relative flex h-10 w-10 shrink-0 items-center justify-center rounded-full hover:bg-blue-50"
            :to="homeTarget ?? homePath"
            :aria-label="t('quickSearch.title')"
            :title="t('quickSearch.title')"
            @click="emit('logo', $event)"
          >
            <div
              class="flex h-8 w-8 shrink-0 items-center justify-center -skew-x-12"
              aria-hidden="true"
            >
              <!-- Static SVG bundled with the application. -->
              <!-- eslint-disable vue/no-v-html -->
              <div
                class="logo-svg-container"
                :class="{ 'animate-rotate-3d': animate }"
                v-html="logoSvgRaw"
              ></div>
              <!-- eslint-enable vue/no-v-html -->
            </div>
          </RouterLink>
        </nav>
        <SearchForm
          v-if="!route.meta.lingoShell"
          :key="route.path + (state.activity ? ':activity' : '')"
          class="min-w-0 flex-1"
          role="search"
          all-sources
          :submit-only="state.submitOnly"
          :activity="state.activity"
          :initial-query="state.query"
          :initial-mode="state.mode"
          @search="search"
        />
        <div v-else class="min-w-0 flex-1">
          <slot name="lingo" />
        </div>
        <slot />
        <div class="topbar-actions lg:contents">
          <div
            class="flex min-w-0 items-center space-x-1 lg:space-x-2 max-[380px]:[&>a]:!min-w-10 max-[380px]:[&>a]:!px-2"
          >
            <slot name="actions" />
          </div>
        </div>
      </div>
    </div>
  </header>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { useRoute, useRouter, type RouteLocationRaw } from 'vue-router'
import { Menu, X } from '@lucide/vue'
import { useI18n } from 'vue-i18n'
import SearchForm from '@/components/SearchForm.vue'
import { useTopbarSearch } from '@/composables/useTopbarSearch'
import { activityResultQuery, topbarSearchState } from '@/utils/routeQuery'
import logoSvgRaw from '../../../public/assets/icons/favicon.svg?raw'

const { t } = useI18n()
const props = defineProps<{
  homePath: string
  homeTarget?: RouteLocationRaw
  menuId: string
  open: boolean
  dialog?: boolean
  animate?: boolean
}>()
const route = useRoute()
const router = useRouter()
const pageSearch = useTopbarSearch()
const state = computed(() => topbarSearchState(props.homePath, route.path, route.query))
function search(payload: { query: string; mode: string }) {
  if (pageSearch?.value) return pageSearch.value(payload)
  if (payload.query)
    void router.push({
      path: props.homePath,
      query: activityResultQuery('dictionary', payload.query, false),
    })
}
const emit = defineEmits<{ toggle: []; logo: [event: MouseEvent] }>()
const menu = ref<HTMLElement | null>(null)
defineExpose({ menu })
</script>

<style scoped>
@media (width < 1024px) {
  .topbar-actions {
    display: grid;
    grid-template-columns: 1fr;
    transition:
      grid-template-columns 200ms,
      opacity 200ms,
      visibility 200ms;
  }

  .search-form:focus-within ~ .topbar-actions {
    grid-template-columns: 0fr;
    overflow: clip;
    opacity: 0;
    visibility: hidden;
    pointer-events: none;
  }
}

@media (prefers-reduced-motion: reduce) {
  .topbar-actions {
    transition: none;
  }
}
</style>
