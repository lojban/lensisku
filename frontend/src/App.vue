<template>
  <UnsavedChangesDialog />
  <BackgroundComponent />
  <div v-if="showSeasonalEffects" class="snowflakes" aria-hidden="true">
    <div
      v-for="(flake, index) in snowflakes"
      :key="index"
      class="sihesle"
      :style="{ left: `${flake.left}%`, 'animation-delay': `${flake.delay1}s, ${flake.delay2}s` }"
    >
      {{ index % 2 === 0 ? '❅' : '❆' }}
    </div>
  </div>

  <div v-if="showSeasonalEffects && showPyro" class="pyro" />
  <!-- Full-viewport spinner only while the first client route boots (prerendered shell + auth).
       Later navigations keep the current page live and show the top progress bar instead. -->
  <div
    v-if="booting"
    class="route-layout-overlay"
    role="progressbar"
    :aria-label="$t('components.loadingSpinner.loadingDefault')"
  >
    <LoadingSpinner variant="inline" />
  </div>
  <div class="app-layout-column" :class="{ 'app-layout-column--switching': booting }">
    <!-- Mobile-optimized header (omit on routes with meta.hideTopBar, e.g. full-bleed experiences) -->

    <header v-if="!route.meta.hideTopBar" class="app-header-bar">
      <div class="app-header-inner">
        <!-- Main header content -->
        <div class="flex items-center justify-between h-12">
          <!-- Logo + Toggle Menu Button -->
          <div class="flex items-center">
            <div ref="mobileNavRef" class="lg:hidden">
              <button
                type="button"
                aria-controls="mobile-navigation"
                :aria-expanded="isMenuOpen"
                class="z-20 cursor-pointer rounded-md p-3 text-gray-600 transition-colors duration-200 hover:bg-gray-100 lg:hidden"
                :aria-label="$t('toggleMenu')"
                @click.stop="isMenuOpen = !isMenuOpen"
              >
                <Menu v-if="!isMenuOpen" class="h-6 w-6" /> <X v-else class="h-6 w-6" />
              </button>
              <AppMobileNavMenu
                id="mobile-navigation"
                :show="isMenuOpen"
                @close="isMenuOpen = false"
                @logout="handleLogout"
              />
            </div>
            <!-- Logo - Always visible -->
            <a
              :href="homePath"
              :title="$t('quickSearch.title')"
              :aria-label="[$t('logoText'), $t('quickSearch.title')].join(' — ')"
              :aria-keyshortcuts="shortcut || undefined"
              class="input-field flex items-center gap-2 max-[439px]:!px-2 !h-10 !py-1 no-underline cursor-pointer select-none"
              @click="handleLogoClick"
            >
              <div class="flex h-8 w-8 shrink-0 items-center justify-center -skew-x-12">
                <!-- eslint-disable vue/no-v-html -->
                <div
                  role="img"
                  :aria-label="$t('logoText')"
                  class="logo-svg-container"
                  :class="{ 'animate-rotate-3d': showPyro }"
                  v-html="logoSvgRaw"
                ></div>
                <!-- eslint-enable vue/no-v-html -->
              </div>
              <span class="select-none font-medium italic leading-none">{{ $t('logoText') }}</span>
              <kbd
                v-if="searchHint"
                class="hidden rounded border bg-white px-1 text-xs text-slate-600 xl:inline"
                >{{ searchHint }}</kbd
              >
            </a>
          </div>
          <!-- Desktop Navigation - Hidden on mobile -->
          <nav class="hidden lg:ml-4 lg:flex items-center space-x-0 md:space-x-1 lg:space-x-2">
            <NavLink to="/lingo/courses" class="navbar-item">
              <GraduationCap class="h-5 w-5" /> {{ $t('nav.learn') }}
            </NavLink>
            <NavLink v-if="auth.state.isLoggedIn" to="/library" class="navbar-item">
              <StarsIcon class="h-5 w-5" /> {{ $t('nav.library') }}
            </NavLink>
            <NavLink to="/activity" class="navbar-item relative">
              <span class="navbar-item-badge-wrap"
                ><Clock4 class="h-5 w-5" /><span v-if="hasNewActivity" class="activity-unread-dot"
              /></span>
              {{ $t('activityFeed.title') }}
            </NavLink>
            <div
              ref="moreNavRef"
              class="relative"
              @pointerenter="previewMore"
              @pointerleave="previewingMore = false"
              @focusin="keepMoreOpen"
            >
              <Button
                variant="topbar"
                type="button"
                :aria-expanded="moreVisible"
                aria-controls="more-navigation"
                :aria-label="$t('nav.more')"
                @click.stop="toggleMore"
              >
                <span class="hidden xl:inline"> {{ $t('nav.more') }} </span>
                <ChevronDown class="h-5 w-5" :stroke-width="2.5" :absolute-stroke-width="true" />
              </Button>
              <div
                id="more-navigation"
                class="nav-dropdown-panel right-0 top-auto w-max max-w-96 pt-0 lg:left-0 lg:right-auto"
                :class="moreVisible ? 'flex' : 'hidden'"
              >
                <div class="nav-dropdown-sheet max-h-[calc(100dvh-4rem)] overflow-y-auto">
                  <div class="nav-menu-stack grid grid-cols-1 gap-2 px-2">
                    <NavLink to="/create" class="mobile-nav-row" @click="closeNavMenus">
                      <FilePlus class="h-5 w-5" /> {{ $t('creation.create') }}
                    </NavLink>
                    <NavLink
                      v-if="auth.state.isLoggedIn"
                      to="/users"
                      class="mobile-nav-row"
                      @click="closeNavMenus"
                    >
                      <Users class="h-5 w-5" />
                      {{
                        auth.state.authorities?.includes('manage_roles')
                          ? $t('nav.iamUsers')
                          : $t('nav.usersLanguages')
                      }}
                    </NavLink>
                    <NavLink to="/assistant" class="mobile-nav-row" @click="closeNavMenus">
                      <Bot class="h-5 w-5" /> {{ $t('nav.assistant') }}
                    </NavLink>
                    <NavLink to="/semantic-graph" class="mobile-nav-row" @click="closeNavMenus">
                      <Share2 class="h-5 w-5" /> {{ $t('nav.semanticGraph') }}
                    </NavLink>
                    <NavLink
                      v-if="!auth.state.isLoggedIn"
                      to="/export/cached"
                      class="mobile-nav-row"
                      @click="closeNavMenus"
                    >
                      <DownloadIcon class="h-5 w-5" /> {{ $t('nav.cachedExports') }}
                    </NavLink>
                    <NavLink
                      v-if="auth.state.isLoggedIn"
                      to="/export"
                      class="mobile-nav-row"
                      @click="closeNavMenus"
                    >
                      <ExportIcon class="h-5 w-5" /> {{ $t('nav.export') }}
                    </NavLink>
                    <NavLink
                      v-if="
                        auth.state.isLoggedIn && auth.state.authorities?.includes('bulk_import')
                      "
                      to="/bulk-import"
                      class="mobile-nav-row"
                      @click="closeNavMenus"
                    >
                      <ImportIcon class="h-5 w-5" /> {{ $t('nav.bulkImport') }}
                    </NavLink>
                  </div>
                  <div class="my-2 border-t border-gray-200" />
                  <div class="nav-menu-stack grid grid-cols-1 gap-2 px-2" @click.stop>
                    <LocaleSelect />
                    <ButtonThemeSelect />
                    <SearchShortcutSettings />
                  </div>
                </div>
              </div>
            </div>
          </nav>
          <!-- Auth Buttons - Optimized for mobile -->
          <div class="flex items-center space-x-1 lg:space-x-2">
            <template v-if="!auth.state.isLoading">
              <template v-if="auth.state.isLoggedIn">
                <NavLink
                  :to="{ path: '/activity', query: { feed: 'news' } }"
                  class="navbar-item lg:hidden"
                  :aria-label="$t('recentChanges.news')"
                >
                  <Bell class="h-5 w-5" />
                </NavLink>
                <NavLink
                  to="/library"
                  class="navbar-item lg:hidden"
                  :aria-label="$t('nav.library')"
                >
                  <StarsIcon class="h-5 w-5" />
                </NavLink>
                <NavLink to="/mi" class="navbar-item" :aria-label="$t('mePage.profile')">
                  <BookmarkCheck class="h-5 w-5" />
                  <span class="hidden xl:inline">{{ $t('mePage.profile') }}</span>
                </NavLink>
                <Button
                  variant="topbar"
                  class="hidden lg:flex"
                  :aria-label="$t('nav.logout')"
                  @click="handleLogout"
                >
                  <LogOut class="h-5 w-5" />
                  <span class="hidden xl:inline">{{ $t('nav.logout') }}</span>
                </Button>
              </template>
              <template v-else>
                <!-- Mobile guests: labelled Learn entry instead of the news bell. -->
                <NavLink
                  to="/lingo/courses"
                  class="navbar-item lg:hidden"
                  :aria-label="$t('nav.learn')"
                >
                  <GraduationCap class="h-5 w-5" />
                  <span class="hidden min-[380px]:inline">{{ $t('nav.learn') }}</span>
                </NavLink>
                <NavLink to="/signup" class="btn-signup" :aria-label="$t('nav.signUp')">
                  <UserPlus class="h-5 w-5" />
                  <span class="hidden lg:inline">{{ $t('nav.signUp') }}</span>
                </NavLink>
                <NavLink to="/login" class="btn-login" :aria-label="$t('nav.logIn')">
                  <LogIn class="h-5 w-5" />
                  <span class="hidden lg:inline">{{ $t('nav.logIn') }}</span>
                </NavLink>
              </template>
            </template>
          </div>
        </div>
      </div>
    </header>
    <AppFixedBanners
      :show-test-data-warning="showTestDataWarning"
      :show-unconfirmed-warning="showUnconfirmedWarning"
      :discord-chat-url="discordChatUrl"
      :is-resending-confirmation="isResendingConfirmation"
      :resend-confirmation-success="resendConfirmationSuccess"
      @resend-confirmation="handleResendConfirmation"
    />
    <!-- Global Error Display -->
    <div class="flex justify-center">
      <div v-if="error?.message" class="w-full max-w-lg px-4">
        <Error
          v-if="error?.message"
          :message="error.message"
          :details="error.details != null ? String(error.details) : ''"
          @close="clearError"
        />
      </div>
    </div>
    <ToastFloat
      :show="!!successToast"
      :message="successToast?.message ?? ''"
      :duration="successToast?.duration ?? DEFAULT_SUCCESS_TOAST_DURATION_MS"
      :extra-component="successToast?.extraComponent ?? null"
      :extra-props="successToast?.extraProps ?? null"
      :close-label="$t('modal.close')"
      type="success"
      @close="clearSuccess"
    />

    <!-- PWA Install Prompt -->
    <PWAInstallPrompt />
    <!-- Main content -->
    <main
      class="main-content"
      :class="[
        { 'scrollbar-always': route.meta.alwaysShowScrollbar },
        route.meta.fullHeight ? 'main-content--no-scroll' : '',
        route.meta.hideTopBar ? 'main-content--no-topbar' : '',
      ]"
    >
      <div
        id="main-child"
        class="mx-auto relative flex flex-col"
        :class="[
          route.meta.lingoShell ? 'max-w-none w-full' : 'max-w-4xl',
          route.meta.contentTopPaddingMainOnly || route.meta.authFullBleed || route.meta.fullHeight
            ? 'pt-0'
            : 'pt-3',
          route.meta.fullHeight ? 'main-child-full-height w-full' : 'main-child-min-height',
          route.meta.authFullBleed || route.meta.lingoShell ? 'main-child--auth-fullbleed' : '',
        ]"
      >
        <div
          ref="routeStageRef"
          class="relative flex-1"
          :class="[
            route.meta.contentTopPaddingMainOnly ||
            route.meta.authFullBleed ||
            route.meta.fullHeight
              ? 'px-0'
              : 'px-3',
            { 'main-child-inner-full-height': route.meta.fullHeight },
            !route.meta.authFullBleed &&
            !route.meta.fullHeight &&
            !route.meta.contentTopPaddingMainOnly
              ? 'flex flex-col gap-4 page-fab-clearance'
              : '',
          ]"
        >
          <!-- Router navigation in flight (guards + lazy chunk); the current page stays live. -->
          <Teleport to="body">
            <div
              v-if="showNavProgress"
              class="route-progress"
              role="progressbar"
              aria-valuemin="0"
              aria-valuemax="100"
              :aria-label="$t('components.loadingSpinner.loadingDefault')"
            >
              <span class="route-progress__bar" />
            </div>
          </Teleport>
          <LoadingSpinner v-if="auth.state.isLoading" variant="page" />
          <div
            class="relative min-h-0 min-w-0"
            :class="route.meta.fullHeight ? 'full-height-route-host h-full' : 'flow-root'"
          >
            <router-view v-if="!auth.state.isLoading" v-slot="{ Component, route: childRoute }">
              <component
                :is="Component"
                :key="childRoute.path"
                v-bind="metaProps(childRoute.meta.props)"
                v-on="
                  isHomePage
                    ? {
                        search: performSearch,
                        'view-message': viewMessage,
                        'view-thread': viewThread,
                      }
                    : {}
                "
              />
            </router-view>
          </div>
        </div>

        <!-- Non-fullHeight: notice after content. fullHeight hosts append it inside their scroll column. -->
        <PublicDomainNotice v-if="!route.meta.fullHeight" />
      </div>
    </main>
  </div>
  <div
    v-if="!route.meta.hideFab"
    class="pointer-events-none fixed inset-x-0 bottom-4 z-50 flex justify-center"
  >
    <div class="pointer-events-none relative w-full max-w-4xl">
      <div class="fab-anchor">
        <CreateMenu floating />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  Users,
  LogIn,
  LogOut,
  UserPlus,
  ChevronDown,
  X,
  Clock4,
  GraduationCap,
  BookmarkCheck,
  Bot,
  Share2,
  Bell,
  FilePlus,
} from '@lucide/vue'
import { Menu } from '@lucide/vue' // Explicitly import Menu if it was missed by auto-sort
import { ref, onMounted, onBeforeUnmount, watch, computed, nextTick } from 'vue'
import { useRouter, useRoute } from 'vue-router'

import { useI18n } from 'vue-i18n'
import { useHead } from '@vueuse/head'
import { jwtDecode } from 'jwt-decode'

import Error from '@/components/Error.vue'
import ToastFloat from '@/components/ToastFloat.vue'
import PWAInstallPrompt from '@/components/messaging/shared/PWAInstallPrompt.vue'
import { resendConfirmation } from '@/api'
import { Button, DownloadIcon, ExportIcon, ImportIcon, StarsIcon } from '@packages/ui'

import BackgroundComponent from './components/BackgroundComponent.vue'
import { useGlobalSearchShortcut, useSearchShortcut } from '@/composables/useSearchShortcut'
import AppFixedBanners from './components/layout/AppFixedBanners.vue'
import AppMobileNavMenu from './components/layout/AppMobileNavMenu.vue'
import SearchShortcutSettings from '@/components/layout/SearchShortcutSettings.vue'
import ButtonThemeSelect from './components/layout/ButtonThemeSelect.vue'
import LocaleSelect from './components/layout/LocaleSelect.vue'
import NavLink from './components/NavLink.vue'
import { normalizeSearchQuery } from '@/utils/searchQueryUtils'
import { compactQuery, queryStr } from '@/utils/routeQuery'
import { provideAuth } from './composables/useAuth'
import { useCollectionsCache } from './composables/useCollectionsCache'
import { provideError } from './composables/useError'
import {
  DEFAULT_SUCCESS_TOAST_DURATION_MS,
  provideSuccessToast,
} from './composables/useSuccessToast'
import { useNotifications } from '@/services/messaging/NotificationService'
import { useButtonTheme } from './composables/useButtonTheme'
import { useActivityUnread } from './composables/useActivityUnread'
import CreateMenu from './components/CreateMenu.vue'
import LoadingSpinner from './components/LoadingSpinner.vue'
import PublicDomainNotice from './components/PublicDomainNotice.vue'
import UnsavedChangesDialog from './components/UnsavedChangesDialog.vue'
import { localeCaptureGroupRegex, supportedLocales } from './config/locales'
import {
  noindexRoutes,
  routeDescriptionKeys,
  routeDescriptions,
  routeTitleKeys,
  routeTitles,
  siteOrigin,
} from './config/routeSeo'

import logoSvgRaw from '../public/assets/icons/favicon.svg?raw'

const i18n = useI18n()
const $t = i18n.t
const $locale = i18n.locale

const router = useRouter()
const route = useRoute()
const routeStageRef = ref<HTMLElement | null>(null)

const seoRouteName = computed(() => String(route.name || '').replace(/-(en|jbo|ru|ja|zh)$/, ''))
const seoNoindex = computed(() => noindexRoutes.has(seoRouteName.value))
const seoTitle = computed(() => {
  const name = seoRouteName.value
  const key = seoNoindex.value ? routeTitleKeys[name] : `seo.publicTitles.${name}`
  const title = key && i18n.te(key) ? i18n.t(key) : routeTitles[name]
  return title ? `${title} | ${i18n.t('seo.baseTitle')}` : i18n.t('seo.baseTitle')
})
const seoDescription = computed(() => {
  const name = seoRouteName.value
  const key = seoNoindex.value ? routeDescriptionKeys[name] : `seo.publicDescriptions.${name}`
  return key && i18n.te(key)
    ? i18n.t(key)
    : routeDescriptions[name] || i18n.t('seo.defaultDescription')
})
const seoUrl = computed(() => `${siteOrigin}${route.path.replace(/\/$/, '')}`)

// Route defaults also cover pages without their own useSeoHead call. Page-level
// metadata takes precedence when content is available (for example, a word definition).
useHead({
  title: seoTitle,
  meta: computed(() => [
    { property: 'og:title', content: seoTitle.value },
    { property: 'og:site_name', content: i18n.t('seo.baseTitle') },
    { property: 'og:type', content: 'website' },
    { property: 'og:locale', content: i18n.locale.value.replace('-', '_') },
    { name: 'twitter:card', content: 'summary' },
    { name: 'twitter:title', content: seoTitle.value },
    { name: 'description', content: seoDescription.value, key: 'description' },
    { property: 'og:description', content: seoDescription.value },
    { name: 'twitter:description', content: seoDescription.value },
    ...(seoNoindex.value
      ? [{ name: 'robots', content: 'noindex, nofollow', key: 'robots' }]
      : [{ property: 'og:url', content: seoUrl.value }]),
  ]),
  link: computed(() => {
    if (seoNoindex.value || !route.name) return []
    const pathWithoutLocale = route.path
      .replace(/\/$/, '')
      .replace(/^\/(en|jbo|ru|ja|zh)(?=\/|$)/, '')
    return [
      { rel: 'canonical', href: seoUrl.value, key: 'canonical' },
      ...supportedLocales.map((locale) => ({
        rel: 'alternate',
        hreflang: locale,
        href: `${siteOrigin}/${locale}${pathWithoutLocale}`,
        key: `alternate-${locale}`,
      })),
      {
        rel: 'alternate',
        hreflang: 'x-default',
        href: `${siteOrigin}/en${pathWithoutLocale}`,
        key: 'alternate-x-default',
      },
    ]
  }),
  htmlAttrs: computed(() => ({ lang: i18n.locale.value })),
})

const isHomePage = computed(
  () => route.name === 'Home' || (typeof route.name === 'string' && route.name.startsWith('Home-'))
)

const homePath = computed(() => {
  const localeMatch = route.path.match(localeCaptureGroupRegex)
  return `/${localeMatch ? localeMatch[1] : ($locale.value as string) || 'en'}`
})

function metaProps(p: unknown): Record<string, unknown> {
  return p !== null && typeof p === 'object' && !Array.isArray(p)
    ? (p as Record<string, unknown>)
    : {}
}
const searchQuery = ref('')
const searchMode = ref('messages')
const auth = provideAuth()
const { preload: preloadCollections, clear: clearCollectionsCache } = useCollectionsCache()
const { initButtonTheme } = useButtonTheme()
const { hasNewActivity, refresh: refreshActivityBadge } = useActivityUnread()
const { error, clearError } = provideError()
const { successToast, clearSuccess } = provideSuccessToast()
const isMenuOpen = ref(false)
const isMoreNavOpen = ref(false)
const mobileNavRef = ref<HTMLElement | null>(null)
const moreNavRef = ref<HTMLElement | null>(null)
const previewingMore = ref(false)
const moreVisible = computed(() => isMoreNavOpen.value || previewingMore.value)

function previewMore(event: PointerEvent) {
  if (event.pointerType === 'mouse') previewingMore.value = true
}

function keepMoreOpen(event: FocusEvent) {
  // Moving into a hover preview by Tab should keep it open when the pointer leaves.
  if (previewingMore.value && event.target !== moreNavRef.value?.firstElementChild) {
    isMoreNavOpen.value = true
  }
}

function toggleMore() {
  previewingMore.value = false
  isMoreNavOpen.value = !isMoreNavOpen.value
}
const showPyro = ref(false)
const discordChatUrl = 'https://discord.gg/4KhzRzpmVr'
const showTestDataWarning = import.meta.env.VITE_SHOW_TEST_DATA_WARNING === 'true'
const isResendingConfirmation = ref(false)
const resendConfirmationSuccess = ref(false)

const showUnconfirmedWarning = computed(() => {
  return (
    auth.state.isLoggedIn &&
    !auth.state.isLoading &&
    (auth.state.role.toLowerCase() === 'unconfirmed' || !auth.state.email_confirmed)
  )
})

const rnd = (max, min = 1) => ((Math.random() * max) / min).toFixed(2)

const isWinterSeason = computed(() => {
  const now = new Date()
  const year = now.getFullYear()
  const startDate = new Date(year, 11, 5) // December 5
  const endDate = new Date(year + 1, 0, 1) // January 1 next year
  return now >= startDate && now < endDate
})

// Lingo (Duolingo-style) routes use their own full-bleed shell: no ambient snow or fireworks there.
const isLingoRoute = computed(
  () => Boolean(route.meta.lingoShell) || /(^|\/)lingo(\/|$)/.test(route.path)
)
const showSeasonalEffects = computed(() => isWinterSeason.value && !isLingoRoute.value)

const generateSnowflakes = () =>
  Array(6)
    .fill(null)
    .map(() => ({
      left: rnd(100),
      delay1: rnd(30),
      delay2: rnd(3),
    }))

const snowflakes = ref(generateSnowflakes())

let pyroTimer: ReturnType<typeof setTimeout> | undefined
const triggerPyro = () => {
  showPyro.value = true
  if (pyroTimer) clearTimeout(pyroTimer)
  pyroTimer = setTimeout(() => {
    showPyro.value = false
  }, 3000)
}

const { shortcut, hint: searchHint } = useSearchShortcut()
const focusDictionary = async () => {
  closeNavMenus()
  if (!isHomePage.value) {
    // HomePage focuses the search field when the initial filters finish loading.
    await router.push({ path: homePath.value, query: { mode: 'dictionary' } })
    return
  }
  if (route.query.mode && !['dictionary', 'semantic'].includes(queryStr(route.query.mode))) {
    await router.push({ query: { ...route.query, mode: 'dictionary' } })
    await nextTick()
  }
  document.querySelector('.feed-page__body')?.scrollTo({ top: 0, behavior: 'instant' })
  const input = document.querySelector<HTMLInputElement>('.search-form input[type="text"]')
  input?.focus()
  input?.select()
}
useGlobalSearchShortcut(focusDictionary)

const handleLogoClick = (event: MouseEvent) => {
  if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return
  event.preventDefault()
  triggerPyro()
  void focusDictionary()
}

const performSearch = ({ query, mode }: { query: string; mode: string }) => {
  searchQuery.value = normalizeSearchQuery(query) as string
  searchMode.value = mode
  updateRouteParams()
}

const updateRouteParams = () => {
  router.push({
    query: compactQuery({
      ...route.query,
      q: searchQuery.value || undefined,
      mode: searchMode.value,
    }),
  })
}

const syncFromRoute = () => {
  searchQuery.value = normalizeSearchQuery(queryStr(route.query.q)) as string
  searchMode.value = queryStr(route.query.mode) || 'messages'
}

const closeNavMenus = () => {
  previewingMore.value = false
  isMenuOpen.value = false
  isMoreNavOpen.value = false
}

const handleLogout = () => {
  auth.logout()
  router.push('/login')
  closeNavMenus()
}

const handleResendConfirmation = async () => {
  if (isResendingConfirmation.value) return

  try {
    // Get email from JWT token
    const accessToken = auth.state.accessToken || localStorage.getItem('accessToken')
    if (!accessToken) {
      console.error('No access token available')
      return
    }

    const decoded = jwtDecode<{ email?: string }>(accessToken)
    const email = decoded.email

    if (!email) {
      console.error('No email found in token')
      return
    }

    isResendingConfirmation.value = true
    resendConfirmationSuccess.value = false

    const response = await resendConfirmation(email)

    if (response.data.success) {
      resendConfirmationSuccess.value = true
      // Hide success message after 5 seconds
      setTimeout(() => {
        resendConfirmationSuccess.value = false
      }, 5000)
    }
  } catch (err) {
    console.error('Failed to resend confirmation email:', err)
    // Error handling could be improved with a toast notification
  } finally {
    isResendingConfirmation.value = false
  }
}

const viewMessage = (messageId: string | number) => {
  router.push({ name: 'message', params: { id: String(messageId) } })
}

const viewThread = (subject: string) => {
  router.push({
    name: 'thread',
    params: { subject: encodeURIComponent(subject) },
  })
}

const syncLocaleFromPath = (path: string) => {
  const localeMatch = path.match(localeCaptureGroupRegex)
  if (localeMatch && localeMatch[1] !== $locale.value) {
    $locale.value = localeMatch[1]
  }
}

// Route path: locale, chrome cleanup, optional main scroll (DOM only on client).
function stripModeParam(fullPath: string) {
  const [pathQuery, hash = ''] = fullPath.split('#')
  const [path, qs = ''] = pathQuery.split('?')
  const params = new URLSearchParams(qs)
  params.delete('mode')
  return `${path}?${params.toString()}#${hash}`
}

watch(
  () => route.fullPath,
  async (next, prev) => {
    syncLocaleFromPath(route.path)
    closeNavMenus()
    clearError()
    if (!route.meta.scrollMainToTopOnNavigate || typeof document === 'undefined') return
    // A Learn/Edit toggle (`?mode=`) morphs the page in place: keep the scroll position.
    if (prev && stripModeParam(next) === stripModeParam(prev)) return
    await nextTick()
    document.querySelector('.main-content')?.scrollTo({ top: 0, behavior: 'auto' })
  },
  { immediate: true }
)

watch(() => route.query, syncFromRoute, { deep: true })

// Preload the user's collection list so CollectionWidget opens instantly.
watch(
  () => [auth.state.isLoading, auth.state.isLoggedIn] as const,
  ([isLoadingAuth, isLoggedIn]) => {
    if (isLoadingAuth) return
    if (isLoggedIn) {
      void preloadCollections()
    } else {
      clearCollectionsCache()
    }
  },
  { immediate: true }
)

/** True in the prerendered HTML and until the first client route has rendered with auth known. */
const booting = ref(true)

/**
 * Single navigation state: true from beforeEach until the router resolves (guards + lazy route
 * chunk) or fails. The outgoing page stays mounted and interactive meanwhile; the new page owns
 * its own loading UI. The bar appears only if the navigation takes longer than NAV_BAR_DELAY_MS.
 */
const NAV_BAR_DELAY_MS = 120
const showNavProgress = ref(false)
let navBarTimer: ReturnType<typeof setTimeout> | null = null
const endNavigation = () => {
  if (navBarTimer) clearTimeout(navBarTimer)
  navBarTimer = null
  showNavProgress.value = false
}
const removeNavBefore = router.beforeEach((to, from) => {
  if (to.path === from.path || navBarTimer || showNavProgress.value) return
  navBarTimer = setTimeout(() => {
    navBarTimer = null
    showNavProgress.value = true
  }, NAV_BAR_DELAY_MS)
})
const removeNavAfter = router.afterEach(endNavigation)
const removeNavError = router.onError(endNavigation)

onMounted(async () => {
  await router.isReady()
  // The default Activity listing marks the latest event after its first successful load.
  if (seoRouteName.value !== 'Activity' || Object.keys(route.query).length)
    void refreshActivityBadge()
  if (auth.state.isLoading) {
    await new Promise<void>((resolve) => {
      const stop = watch(
        () => auth.state.isLoading,
        (loading) => {
          if (loading) return
          stop()
          resolve()
        }
      )
    })
  }
  await nextTick()
  booting.value = false
})

function closeOutsideNavigation(event: Event) {
  if (!(event.target instanceof Node)) return
  if (!mobileNavRef.value?.contains(event.target)) isMenuOpen.value = false
  if (!moreNavRef.value?.contains(event.target)) {
    isMoreNavOpen.value = false
    previewingMore.value = false
  }
}

function dismissNavigation(event: KeyboardEvent) {
  if (event.key !== 'Escape' || event.defaultPrevented) return
  const menu = isMenuOpen.value ? mobileNavRef.value : moreVisible.value ? moreNavRef.value : null
  if (!menu) return
  closeNavMenus()
  // A hover-only preview must not steal focus from another control.
  if (menu.contains(document.activeElement)) {
    event.preventDefault()
    menu.querySelector('button')?.focus()
  }
}

const handleResize = () => {
  if (window.innerWidth >= 1024) isMenuOpen.value = false
  else {
    isMoreNavOpen.value = false
    previewingMore.value = false
  }
}

onMounted(() => {
  const { setupInstallPrompt } = useNotifications()
  setupInstallPrompt()
  initButtonTheme()
  handleResize()
  window.addEventListener('resize', handleResize)
  document.addEventListener('click', closeOutsideNavigation)
  document.addEventListener('focusin', closeOutsideNavigation)
  document.addEventListener('keydown', dismissNavigation)
})

onBeforeUnmount(() => {
  removeNavBefore()
  removeNavAfter()
  removeNavError()
  endNavigation()
  window.removeEventListener('resize', handleResize)
  document.removeEventListener('click', closeOutsideNavigation)
  document.removeEventListener('focusin', closeOutsideNavigation)
  document.removeEventListener('keydown', dismissNavigation)
})
</script>

<style lang="postcss">
.app-header-bar :is(button, a, select, summary, input):focus-visible {
  outline: 2px solid #1d4ed8;
  outline-offset: 2px;
}

.route-layout-overlay {
  position: fixed;
  inset: 0;
  z-index: 60;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #fff;
}

/* Hidden (not just covered) so nothing underneath counts as a layout shift. */
.app-layout-column--switching {
  visibility: hidden;
}

/*
 * Prefer 100svh over 100vh / 100dvh for layout chrome:
 * - vh often matches the large viewport (toolbar hidden) → content jumps when chrome toggles
 * - dvh resizes as the toolbar shows/hides → layout shift while scrolling
 * - svh is the small viewport (toolbar visible) → stable height when chrome collapses
 */
body {
  min-height: 100vh;
  min-height: 100svh;
}

body::before {
  content: '';
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(255, 255, 255, 0.7);
  z-index: -1;
}

header,
footer {
  background: repeating-linear-gradient(#f8f8f8, #f8f8f8 4px, #ffffff 4px, #ffffff 8px);
  place-content: center center;
}

.main-content {
  flex: 1 1 0;
  min-height: 0;
}

.main-content > * {
  @apply bg-transparent md:bg-zinc-50/75 md:border-x;
  min-height: 100%;
}

/* Login / signup: global BackgroundComponent + body::before stay visible; no zinc column over the art */
.main-content > #main-child.main-child--auth-fullbleed {
  @apply bg-transparent md:bg-transparent md:border-0;
}

/* Aqua Scrollbar Styles */
::-webkit-scrollbar {
  width: 15px;
  height: 15px;
}

::-webkit-scrollbar-track {
  background: rgb(236, 236, 236);
  border-radius: 8px;
}

::-webkit-scrollbar-thumb {
  background-image: linear-gradient(
    to right,
    #375abb 0%,
    #8bb4e3 21%,
    #84b4e9 38%,
    #3f8ae0 40%,
    #95e0ff 86%,
    #63abf2 100%
  );
  box-shadow:
    inset 0 1px #0028ab,
    inset 0 -1px #0028ab,
    inset 1px 0 #0028ab,
    inset -1px 0px #0028ab;
  border-radius: 8px;
  border: 2px solid rgb(236, 236, 236);
}

::-webkit-scrollbar-thumb:horizontal {
  background-image: linear-gradient(
    to bottom,
    #375abb 0%,
    #8bb4e3 21%,
    #84b4e9 36%,
    #3f8ae0 44%,
    #95e0ff 86%,
    #63abf2 100%
  );
  border-top-width: 0px;
  border-bottom-width: 0px;
  border-radius: 6px;
  box-shadow:
    inset 0 1px #0028ab,
    inset 0 -1px #0028ab,
    inset 1px 0 #0028ab,
    inset -1px 0px #0028ab;
  border-radius: 8px;
  border: 3px solid rgb(236, 236, 236);
}

::-webkit-scrollbar-thumb:hover {
  background-image: linear-gradient(
    to left,
    #375abb 0%,
    #8bb4e3 21%,
    #84b4e9 38%,
    #3f8ae0 40%,
    #95e0ff 86%,
    #63abf2 100%
  );
  border-radius: 6px;
  box-shadow:
    inset 0 1px #0028ab,
    inset 0 -1px #0028ab,
    inset 1px 0 #0028ab,
    inset -1px 0px #0028ab;
  border-radius: 8px;
  /* background: linear-gradient(to right, #89b6ff 0%, #6da6ff 100%); */
}

::-webkit-scrollbar-thumb:hover:horizontal {
  background-image: linear-gradient(
    to top,
    #375abb 0%,
    #8bb4e3 21%,
    #84b4e9 36%,
    #3f8ae0 44%,
    #95e0ff 86%,
    #63abf2 100%
  );
  border-top-width: 0px;
  border-bottom-width: 0px;
  border-radius: 6px;
  box-shadow:
    inset 0 1px #0028ab,
    inset 0 -1px #0028ab,
    inset 1px 0 #0028ab,
    inset -1px 0px #0028ab;
  border-radius: 8px;
  /* background: linear-gradient(to bottom, #89b6ff 0%, #6da6ff 100%); */
}

@media (max-width: 640px) {
  ::-webkit-scrollbar {
    width: 8px;
    height: 8px;
  }

  ::-webkit-scrollbar-thumb {
    border-width: 0px;
    border-right-width: 1px;
  }

  ::-webkit-scrollbar-thumb:horizontal {
    border-width: 0px;
    border-bottom-width: 1px;
  }
}

.content-wrapper {
  min-height: 100%;
  padding-bottom: 2rem;
}

.main-content {
  overflow-y: auto;
  scrollbar-gutter: stable;
}

.main-content.scrollbar-always {
  overflow-y: scroll;
}

/* Full-height pages (e.g. Lingo study): no scrollbar, child fills main.
   Use small viewport height so layout fits when mobile browser chrome is visible;
   100vh alone is often taller than the visible area and pushes content below the fold. */
.main-content.main-content--no-scroll {
  overflow: hidden;
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
  padding-bottom: env(safe-area-inset-bottom, 0px);
  scrollbar-gutter: auto;
}

.main-content.main-content--no-scroll > #main-child {
  flex: 1 1 0;
  min-height: 0;
  overflow: hidden;
}

/* Feed pages: scroll the full main width; the column keeps the max-w-4xl measure.
   The header and pagination controls match the column by
   centering in the area beside the classic scrollbar (15px, 8px under 640px). */
.main-content.main-content--no-scroll:has(.feed-page) {
  --feed-scrollbar: 15px;
}

@media (max-width: 640px) {
  .main-content.main-content--no-scroll:has(.feed-page) {
    --feed-scrollbar: 8px;
  }
}

.main-content.main-content--no-scroll:has(.feed-page) > #main-child {
  max-width: none;
  width: 100%;
  border-inline: 0;
}

.main-content.main-content--no-scroll:has(.feed-page) .feed-page__body {
  padding: 0;
  overflow-x: hidden;
  scrollbar-gutter: auto;
}

/* Reserve the scrollbar lane for content only so short pages can paint to both edges. */
.main-content.main-content--no-scroll:has(.feed-page) .feed-page__column {
  box-sizing: border-box;
  width: min(100%, 100vw - var(--feed-scrollbar));
  max-width: 56rem;
  margin-left: max(0px, (100vw - var(--feed-scrollbar) - 56rem) / 2);
  margin-right: auto;
  padding: 0.75rem 0.75rem 0;
}

.main-content.main-content--no-scroll:has(.feed-page) .feed-page__header,
.main-content.main-content--no-scroll:has(.feed-page) .feed-page__footer-inner {
  box-sizing: border-box;
  width: min(56rem, calc(100% - var(--feed-scrollbar)));
  max-width: none;
  margin-left: calc((100% - var(--feed-scrollbar) - min(56rem, 100% - var(--feed-scrollbar))) / 2);
  margin-right: calc(
    var(--feed-scrollbar) +
      (100% - var(--feed-scrollbar) - min(56rem, 100% - var(--feed-scrollbar))) / 2
  );
}

/* Prevent page scroll when full-height study is active */
html:has(.main-content.main-content--no-scroll),
body:has(.main-content.main-content--no-scroll) {
  overflow: hidden;
  height: 100%;
}

.main-child-min-height {
  min-height: 100%;
}

.main-child-full-height {
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.main-child-inner-full-height {
  flex: 1 1 0;
  min-height: 0;
  padding-left: 0;
  padding-right: 0;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

/** Host for fullHeight routes: `<router-view>` is the flex item, not the page root. */
.full-height-route-host {
  flex: 1 1 0;
  min-height: 0;
  width: 100%;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.sihesle {
  color: #fff;
  font-size: 1em;
  font-family: Arial, sans-serif;
  text-shadow: 0 0 5px #000;
}

@keyframes sihesle_farlu {
  0% {
    top: -10%;
  }

  100% {
    top: 100%;
  }
}

@keyframes sihesle_slilu {
  0% {
    transform: translateX(0) rotate(0deg);
  }

  50% {
    transform: translateX(80px) rotate(180deg);
  }

  100% {
    transform: translateX(0) rotate(359deg);
  }
}

.sihesle {
  position: fixed;
  top: -10%;
  z-index: 9999;
  user-select: none;
  cursor: default;
  animation-name: sihesle_farlu, sihesle_slilu;
  animation-duration: 40s, 7s;
  animation-timing-function: linear, ease-in-out;
  animation-iteration-count: infinite, infinite;
  animation-play-state: running, running;
}

.pyro {
  z-index: 60;
  position: fixed;
  width: 5px;
  height: 5px;
  border-radius: 50%;
  box-shadow:
    -120px -218.66667px blue,
    248px -16.66667px #00ff84,
    190px 16.33333px #002bff,
    -113px -308.66667px #ff009d,
    -109px -287.66667px #ffb300,
    -50px -313.66667px #ff006e,
    226px -31.66667px #ff4000,
    180px -351.66667px #ff00d0,
    -12px -338.66667px #00f6ff,
    220px -388.66667px #99ff00,
    -69px -27.66667px #ff0400,
    -111px -339.66667px #6200ff,
    155px -237.66667px #00ddff,
    -152px -380.66667px #00ffd0,
    -50px -37.66667px #00ffdd,
    -95px -175.66667px #a6ff00,
    -88px 10.33333px #0d00ff,
    112px -309.66667px #005eff,
    69px -415.66667px #ff00a6,
    168px -100.66667px #ff004c,
    -244px 24.33333px #ff6600,
    97px -325.66667px #ff0066,
    -211px -182.66667px #00ffa2,
    236px -126.66667px #b700ff,
    140px -196.66667px #9000ff,
    125px -175.66667px #00bbff,
    118px -381.66667px #ff002f,
    144px -111.66667px #ffae00,
    36px -78.66667px #f600ff,
    -63px -196.66667px #c800ff,
    -218px -227.66667px #d4ff00,
    -134px -377.66667px #ea00ff,
    -36px -412.66667px #ff00d4,
    209px -106.66667px #00fff2,
    91px -278.66667px #000dff,
    -22px -191.66667px #9dff00,
    139px -392.66667px #a6ff00,
    56px -2.66667px #0099ff,
    -156px -276.66667px #ea00ff,
    -163px -233.66667px #00fffb,
    -238px -346.66667px #00ff73,
    62px -363.66667px #0088ff,
    244px -170.66667px #0062ff,
    224px -142.66667px #b300ff,
    141px -208.66667px #9000ff,
    211px -285.66667px #ff6600,
    181px -128.66667px #1e00ff,
    90px -123.66667px #c800ff,
    189px 70.33333px #00ffc8,
    -18px -383.66667px #00ff33,
    100px -6.66667px #ff008c;
  animation:
    1s bang ease-out 1 backwards,
    1s gravity ease-in 1 backwards,
    3s position linear 1 backwards;
  animation-delay: 0s, 0s, 0s;
}

@keyframes bang {
  from {
    box-shadow:
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white,
      0 0 white;
  }
}

@keyframes gravity {
  to {
    transform: translateY(50px);
    opacity: 0;
  }
}

@keyframes marquee {
  from {
    transform: translateX(100%);
  }

  to {
    transform: translateX(-100%);
  }
}

@keyframes position {
  0%,
  19.9% {
    margin-top: 10%;
    margin-left: 40%;
  }

  20%,
  39.9% {
    margin-top: 40%;
    margin-left: 30%;
  }

  40%,
  59.9% {
    margin-top: 20%;
    margin-left: 70%;
  }

  60%,
  79.9% {
    margin-top: 30%;
    margin-left: 20%;
  }

  80%,
  99.9% {
    margin-top: 30%;
    margin-left: 80%;
  }
}
</style>

<style>
/* Route-change bar. Fixed so it is not covered by the sticky header. */
div.route-progress {
  position: fixed;
  z-index: 60;
  top: 0;
  right: 0;
  left: 0;
  height: 3px;
}

/* Create button. Inside the content column until that column is narrower than the viewport, then 1rem to its right. */
.fab-anchor {
  pointer-events: auto;
  position: absolute;
  bottom: 0;
  right: 1rem;
}

@media (min-width: 960px) {
  .fab-anchor {
    right: -1rem;
  }
}

@keyframes rotate-3d {
  0% {
    transform: rotateY(0deg) rotateX(0deg);
  }

  25% {
    transform: rotateY(180deg) rotateX(0deg);
  }

  50% {
    transform: rotateY(180deg) rotateX(180deg);
  }

  75% {
    transform: rotateY(0deg) rotateX(180deg);
  }

  100% {
    transform: rotateY(0deg) rotateX(0deg);
  }
}

.animate-rotate-3d {
  animation: rotate-3d 3s ease-in-out;
}

#background-container {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: -2;
  background-size: cover;
  background-position: center;
  transition: background-image 1s ease-in-out;
}
</style>
