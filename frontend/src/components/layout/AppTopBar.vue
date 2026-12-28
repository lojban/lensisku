<template>
  <header class="app-header-bar">
    <div class="app-header-inner">
      <div class="flex h-12 items-center justify-between">
        <div class="flex items-center">
          <div ref="menu" class="lg:hidden">
            <button
              type="button"
              :aria-controls="menuId"
              :aria-expanded="open"
              :aria-haspopup="dialog ? 'dialog' : undefined"
              :aria-label="t('toggleMenu')"
              class="z-20 flex h-12 w-12 cursor-pointer items-center justify-center rounded-md text-gray-600 transition-colors duration-200 hover:bg-gray-100"
              @click.stop="emit('toggle')"
            >
              <X v-if="open" class="h-6 w-6" />
              <Menu v-else class="h-6 w-6" />
            </button>
            <slot name="menu" />
          </div>
          <a
            :href="homePath"
            :title="quickSearch ? t('quickSearch.title') : undefined"
            :aria-label="
              quickSearch ? [t('logoText'), t('quickSearch.title')].join(' — ') : t('logoText')
            "
            :aria-keyshortcuts="shortcut || undefined"
            class="input-field flex items-center gap-2 max-[439px]:!px-2 !h-10 !py-1 no-underline cursor-pointer select-none"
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
            <span class="select-none font-medium italic leading-none">{{ t('logoText') }}</span>
            <kbd
              v-if="hint"
              class="hidden rounded border bg-white px-1 text-xs text-slate-600 xl:inline"
              >{{ hint }}</kbd
            >
          </a>
        </div>
        <slot />
        <div class="flex items-center space-x-1 lg:space-x-2">
          <slot name="actions" />
        </div>
      </div>
    </div>
  </header>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { Menu, X } from '@lucide/vue'
import { useI18n } from 'vue-i18n'
import logoSvgRaw from '../../../public/assets/icons/favicon.svg?raw'

const { t } = useI18n()
withDefaults(
  defineProps<{
    homePath: string
    menuId: string
    open: boolean
    dialog?: boolean
    quickSearch?: boolean
    shortcut?: string
    hint?: string
    animate?: boolean
  }>(),
  { shortcut: '', hint: '' }
)
const emit = defineEmits<{ toggle: []; logo: [event: MouseEvent] }>()
const menu = ref<HTMLElement | null>(null)
defineExpose({ menu })
</script>
