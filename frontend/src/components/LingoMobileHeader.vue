<template>
  <!-- Same chrome as App.vue header: logo left, drawer toggle, logout only on the right. -->
  <header class="lingo-mobile-header">
    <div class="lingo-mobile-header-inner">
      <div class="flex h-14 items-center justify-between sm:h-12">
        <div class="flex items-center">
          <button
            type="button"
            class="z-20 cursor-pointer rounded-md p-3 text-gray-600 transition-colors duration-200 hover:bg-gray-100"
            :aria-label="t('toggleMenu')"
            :aria-expanded="showSidebar"
            aria-controls="lingo-navigation"
            aria-haspopup="dialog"
            @click.stop="openSidebar"
          >
            <Menu v-if="!showSidebar" class="h-6 w-6" />
            <X v-else class="h-6 w-6" />
          </button>
          <a
            :href="homePath"
            class="input-field flex cursor-pointer select-none items-center gap-2 !h-10 !py-1 no-underline"
            @click.prevent="handleLogoClick"
          >
            <div class="flex h-8 w-8 shrink-0 items-center justify-center -skew-x-12">
              <!-- eslint-disable vue/no-v-html -->
              <div
                role="img"
                :aria-label="t('logoText')"
                class="logo-svg-container"
                v-html="logoSvgRaw"
              ></div>
              <!-- eslint-enable vue/no-v-html -->
            </div>
            <span class="select-none font-medium italic leading-none">{{ t('logoText') }}</span>
          </a>
        </div>
        <div class="flex items-center space-x-1 sm:space-x-2">
          <template v-if="!auth.state.isLoading && auth.state.isLoggedIn">
            <Button variant="topbar" @click="handleLogout">
              <LogOut class="h-5 w-5" />
              <span>{{ t('nav.logout') }}</span>
            </Button>
          </template>
        </div>
      </div>
    </div>
    <Teleport to="body">
      <dialog
        id="lingo-navigation"
        ref="drawer"
        class="m-0 h-dvh max-h-none w-screen max-w-none bg-transparent p-0 backdrop:bg-black/50"
        :aria-label="t('toggleMenu')"
        @click.self="drawer?.close()"
        @close="showSidebar = false"
      >
        <div v-if="showSidebar" class="lingo-drawer-panel">
          <div class="lingo-drawer-toolbar">
            <button
              type="button"
              class="lingo-icon-btn lingo-icon-btn--muted"
              :aria-label="t('modal.close')"
              autofocus
              @click="drawer?.close()"
            >
              <X class="h-5 w-5" />
            </button>
          </div>
          <LingoSidebar @navigate="drawer?.close()" />
        </div>
      </dialog>
    </Teleport>
  </header>
</template>

<script setup lang="ts">
import { computed, nextTick, ref, onBeforeUnmount, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { LogOut, Menu, X } from '@lucide/vue'
import { Button } from '@packages/ui'
import { useI18n } from 'vue-i18n'
import LingoSidebar from './LingoSidebar.vue'
import logoSvgRaw from '../../public/assets/icons/favicon.svg?raw'
import { localeCaptureGroupRegex } from '../config/locales'
import { useAuth } from '@/composables/useAuth'

const { t, locale } = useI18n()
const route = useRoute()
const router = useRouter()
const auth = useAuth()

const showSidebar = ref(false)
const drawer = ref<HTMLDialogElement>()
async function openSidebar() {
  showSidebar.value = true
  await nextTick()
  drawer.value?.showModal()
}
function closeOnDesktop() {
  if (window.innerWidth >= 1024) drawer.value?.close()
}
onMounted(() => window.addEventListener('resize', closeOnDesktop))
onBeforeUnmount(() => window.removeEventListener('resize', closeOnDesktop))

const homePath = computed(() => {
  const localeMatch = route.path.match(localeCaptureGroupRegex)
  return `/${localeMatch ? localeMatch[1] : (locale.value as string) || 'en'}`
})

async function handleLogoClick() {
  drawer.value?.close()
  await router.push({ path: homePath.value, query: {} })
  await nextTick()
  document.querySelector('.feed-page__body')?.scrollTo({ top: 0, behavior: 'instant' })
}

function handleLogout() {
  auth.logout()
  drawer.value?.close()
  router.push('/login')
}
</script>

<style scoped>
.lingo-drawer-panel {
  animation: slide-in 0.2s ease;
}
@keyframes slide-in {
  from {
    transform: translateX(-100%);
  }
}
@media (prefers-reduced-motion: reduce) {
  .lingo-drawer-panel {
    animation: none;
  }
}
.lingo-mobile-header :focus-visible,
#lingo-navigation :deep(:focus-visible) {
  outline: 2px solid #1d4ed8;
  outline-offset: -2px;
}
</style>
