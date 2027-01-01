<template>
  <div
    v-show="show"
    class="app-nav-drawer fixed lg:hidden top-12 max-h-[calc(100dvh-3rem)] overflow-y-auto left-0 right-0 bg-white shadow-md py-2 z-50"
  >
    <div class="nav-menu-grid">
      <NavLink to="/lingo/courses" class="mobile-nav-row" @click="$emit('close')">
        <GraduationCap class="h-5 w-5" /> {{ t('nav.learn') }}
      </NavLink>
      <NavLink
        v-if="auth.state.isLoggedIn"
        to="/library"
        class="mobile-nav-row"
        @click="$emit('close')"
      >
        <StarsIcon class="h-5 w-5" /> {{ t('nav.library') }}
      </NavLink>
      <NavLink v-if="auth.state.isLoggedIn" to="/mi" class="mobile-nav-row" @click="$emit('close')">
        <BookmarkCheck class="h-5 w-5" /> {{ t('mobileNav.myActivityAndProfile') }}
      </NavLink>
      <Button
        v-if="auth.state.isLoggedIn"
        variant="plain"
        type="button"
        class="nav-link text-nav-link mobile-nav-row w-full"
        @click="$emit('logout')"
      >
        <LogOut class="h-5 w-5" /> {{ t('nav.logout') }}
      </Button>
    </div>
    <div class="mobile-nav-divider my-2 border-t border-gray-200" />
    <div class="nav-menu-grid">
      <NavLink to="/create" class="mobile-nav-row" @click="$emit('close')">
        <FilePlus class="h-5 w-5" /> {{ t('creation.create') }}
      </NavLink>
      <NavLink
        v-if="auth.state.isLoggedIn"
        to="/users"
        class="mobile-nav-row"
        @click="$emit('close')"
      >
        <Users class="h-5 w-5" />
        {{
          auth.state.authorities?.includes('manage_roles')
            ? t('nav.iamUsers')
            : t('nav.usersLanguages')
        }}
      </NavLink>
      <NavLink to="/assistant" class="mobile-nav-row" @click="$emit('close')">
        <Bot class="h-5 w-5" /> {{ t('nav.assistant') }}
      </NavLink>
      <NavLink to="/semantic-graph" class="mobile-nav-row" @click="$emit('close')">
        <Share2 class="h-5 w-5" /> {{ t('nav.semanticGraph') }}
      </NavLink>
      <NavLink
        v-if="!auth.state.isLoggedIn"
        to="/export/cached"
        class="mobile-nav-row"
        @click="$emit('close')"
      >
        <DownloadIcon class="h-5 w-5" /> {{ t('nav.cachedExports') }}
      </NavLink>
      <NavLink
        v-if="auth.state.isLoggedIn"
        to="/export"
        class="mobile-nav-row"
        @click="$emit('close')"
      >
        <ExportIcon class="h-5 w-5" /> {{ t('nav.export') }}
      </NavLink>
      <NavLink
        v-if="auth.state.isLoggedIn && canBulkImport"
        to="/bulk-import"
        class="mobile-nav-row"
        @click="$emit('close')"
      >
        <ImportIcon class="h-5 w-5" /> {{ t('nav.bulkImport') }}
      </NavLink>
    </div>
    <div
      v-if="show"
      class="mobile-nav-settings flex flex-wrap items-center justify-center gap-2 px-2 pt-2 mt-2 border-t border-gray-200"
    >
      <LocaleSelect class="!w-fit max-w-full" />
      <ButtonThemeSelect class="!w-fit max-w-full" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { Button, DownloadIcon, ExportIcon, ImportIcon, StarsIcon } from '@packages/ui'
import { Users, LogOut, GraduationCap, BookmarkCheck, Bot, Share2, FilePlus } from '@lucide/vue'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import NavLink from '@/components/NavLink.vue'
import ButtonThemeSelect from '@/components/layout/ButtonThemeSelect.vue'
import LocaleSelect from '@/components/layout/LocaleSelect.vue'
import { useAuth } from '@/composables/useAuth'

defineProps({
  show: { type: Boolean, default: false },
})

defineEmits<{ close: []; logout: [] }>()

const { t } = useI18n()
const auth = useAuth()
const canBulkImport = computed(() => Boolean(auth.state.authorities?.includes('bulk_import')))
</script>

<style scoped>
.mobile-nav-settings :deep(select) {
  field-sizing: content;
}
.nav-menu-grid > .mobile-nav-row {
  min-height: 2.75rem;
  padding-inline: 0.5rem;
}

@media (max-width: 379px) {
  .nav-menu-grid > .mobile-nav-row {
    font-size: 0.875rem;
    overflow-wrap: anywhere;
  }
}
</style>
