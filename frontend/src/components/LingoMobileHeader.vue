<template>
  <AppTopBar
    class="lg:hidden"
    :home-path="homePath"
    menu-id="lingo-navigation"
    :open="showSidebar"
    dialog
    @toggle="openSidebar"
  >
    <template #lingo><slot /></template>
    <template #actions>
      <button
        v-if="!auth.state.isLoading && auth.state.isLoggedIn"
        type="button"
        class="lingo-btn lingo-btn--default lingo-btn--sm max-sm:lingo-btn--icon"
        :aria-label="t('nav.logout')"
        @click="handleLogout"
      >
        <LogOut class="h-5 w-5" />
        <span class="hidden sm:inline">{{ t('nav.logout') }}</span>
      </button>
    </template>
  </AppTopBar>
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
</template>

<script setup lang="ts">
import { computed, nextTick, ref, onBeforeUnmount, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { LogOut, X } from '@lucide/vue'
import { useI18n } from 'vue-i18n'
import LingoSidebar from './LingoSidebar.vue'
import AppTopBar from './layout/AppTopBar.vue'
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
#lingo-navigation :deep(:focus-visible) {
  outline: 2px solid #16a34a;
  outline-offset: -2px;
}
</style>
