import type { RouteRecordRaw, Router, RouteLocationNormalized, RouteRecord } from 'vue-router'

import { checkAuthStateForGuard } from '../composables/useAuthGuard'

import { supportedLocales, defaultLocale, type SupportedLocale } from '../config/locales'
export type { SupportedLocale } from '../config/locales'

// Eager load HomePage so "/" and locale roots are always preloaded (no lazy chunk).
import HomePage from '../pages/HomePage.vue'

/**
 * Shared route meta for definition/wiki upsert pages (fixed header, inner scroll).
 * `fullHeight` scroll hosts (`UpsertPageLayout` / `FeedPageBody`) render
 * `PublicDomainNotice` at the end of their scroll content. `hideFooter` hides it.
 */
const upsertPageMeta = {
  requiresAuth: true,
  fullHeight: true,
  hideFab: true,
  contentTopPaddingMainOnly: true,
} as const

// Create base routes without locale prefix
// The NotFound route MUST be the last one in this array.
const baseRoutes: Array<RouteRecordRaw> = [
  {
    path: '',
    name: 'Home',
    component: HomePage,
    meta: {
      fullHeight: true,
      contentTopPaddingMainOnly: true,
    },
    props: (route) => ({
      urlSearchQuery: route.query.q,
      urlSearchMode: route.query.mode || 'dictionary',
    }),
  },
  {
    path: '/activity',
    name: 'Activity',
    component: () => import('../pages/ActivityPage.vue'),
    meta: { fullHeight: true },
  },
  { path: '/create', name: 'Create', component: () => import('../pages/CreatePage.vue') },
  {
    path: '/sutra_sisku',
    name: 'FastSearch',
    component: () => import('../pages/FastSearchPage.vue'),
    meta: { alwaysShowScrollbar: true, fullHeight: true },
  },
  {
    path: '/semantic-graph',
    name: 'SemanticGraph',
    component: () => import('../pages/SemanticGraphPage.vue'),
    meta: {
      hideFooter: true,
      contentTopPaddingMainOnly: true,
    },
  },
  {
    path: '/message/:id',
    name: 'MessageDetail',
    component: () => import('../pages/MessageDetail.vue'),
    props: (route) => ({
      id: Number(route.params.id) || undefined,
      searchTerm: route.query.highlight?.toString() || '',
    }),
  },
  {
    path: '/thread/:subject',
    name: 'ThreadView',
    component: () => import('../pages/ThreadView.vue'),
    meta: { fullHeight: true },
    props: (route) => ({
      subject: decodeURIComponent(route.params.subject as string),
      searchTerm: route.query.highlight?.toString() || '',
    }),
  },
  {
    path: '/tiktoknu',
    name: 'Tiktoknu',
    component: () => import('../pages/TiktoknuPage.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      contentTopPaddingMainOnly: true,
    },
  },
  {
    path: '/signup',
    name: 'Signup',
    component: () => import('../pages/SignupPage.vue'),
    meta: { authFullBleed: true },
  },
  {
    path: '/login',
    name: 'Login',
    component: () => import('../pages/LoginPage.vue'),
    meta: { authFullBleed: true },
  },
  {
    path: '/profile',
    name: 'Profile',
    redirect: (to) => ({
      path: to.path.replace(/\/profile\/?$/, '/mi'),
      query: { ...to.query, tab: (to.query.tab as string) || 'profile' },
    }),
  },
  {
    path: '/mi',
    name: 'Me',
    component: () => import('../pages/MePage.vue'),
    meta: {
      requiresAuth: true,
      fullHeight: true,
      hideFooter: true,
    },
  },
  {
    path: '/me',
    name: 'MeAlias',
    redirect: (to) => ({
      path: to.path.replace(/\/me\/?$/, '/mi'),
      query: to.query,
      hash: to.hash,
    }),
  },
  {
    path: '/valsi/add',
    name: 'AddDefinition',
    component: () => import('../pages/UpsertDefinition.vue'),
    meta: upsertPageMeta,
  },
  {
    path: '/definition/markdown',
    name: 'UpsertDefinitionMarkdownNew',
    component: () => import('../pages/UpsertDefinitionMarkdown.vue'),
    meta: upsertPageMeta,
  },
  {
    path: '/definition/markdown/:id',
    name: 'UpsertDefinitionMarkdownEdit',
    component: () => import('../pages/UpsertDefinitionMarkdown.vue'),
    meta: upsertPageMeta,
  },
  {
    path: '/valsi/:sourceTag?/:id',
    name: 'Entry',
    component: () => import('../pages/EntryPage.vue'),
  },
  {
    path: '/definition/:id/edit',
    name: 'EditDefinition',
    component: () => import('../pages/UpsertDefinition.vue'),
    meta: upsertPageMeta,
    props: (route) => ({ id: route.params.id }),
  },
  {
    path: '/definition_link/:id/discussion',
    name: 'DefinitionLinkDiscussion',
    component: () => import('../pages/DefinitionLinkDiscussion.vue'),
    meta: { fullHeight: true },
    props: (route) => ({ id: parseInt(route.params.id as string) }),
  },
  {
    path: '/reset-password',
    name: 'ResetPassword',
    component: () => import('../pages/PasswordReset.vue'),
  },
  {
    path: '/wiki/add',
    name: 'UpsertWiki',
    component: () => import('../pages/UpsertWiki.vue'),
    meta: upsertPageMeta,
  },
  {
    path: '/wiki/id/:definitionId',
    name: 'WikiById',
    component: () => import('../pages/WikiArticle.vue'),
    props: (route) => ({
      definitionId: route.params.definitionId,
    }),
  },
  {
    path: '/wiki/:word(.*)/edit',
    name: 'EditWiki',
    component: () => import('../pages/UpsertWiki.vue'),
    meta: upsertPageMeta,
  },
  {
    path: '/wiki/:title(.*)',
    name: 'WikiArticle',
    component: () => import('../pages/WikiArticle.vue'),
    props: (route) => ({
      title: decodeURIComponent(route.params.title as string),
    }),
  },
  {
    path: '/comments',
    name: 'CommentList',
    component: () => import('../pages/CommentList.vue'),
    meta: {
      hideFab: true,
      fullHeight: true,
      contentTopPaddingMainOnly: true,
    },
    props: (route) => ({
      valsiId: parseInt(route.query.valsi_id as string) || 0,
      natlangWordId: parseInt(route.query.natlang_word_id as string) || 0,
      definitionId: parseInt(route.query.definition_id as string) || 0,
      collectionId: parseInt(route.query.collection_id as string) || 0,
      commentId: parseInt(route.query.comment_id as string) || 0,
      scrollTo: parseInt(route.query.scroll_to as string) || 0,
      threadId: parseInt(route.query.thread_id as string) || 0,
    }),
  },
  {
    path: '/comments/thread',
    name: 'comments-thread',
    component: () => import('../pages/CommentList.vue'),
    meta: {
      hideFab: true,
      fullHeight: true,
      contentTopPaddingMainOnly: true,
    },
    props: (route) => ({
      valsiId: parseInt(route.query.valsi_id as string) || 0,
      natlangWordId: parseInt(route.query.natlang_word_id as string) || 0,
      definitionId: parseInt(route.query.definition_id as string) || 0,
      collectionId: parseInt(route.query.collection_id as string) || 0,
      commentId: parseInt(route.query.comment_id as string) || 0,
    }),
  },
  {
    path: '/comments/new-thread',
    name: 'NewThread',
    component: () => import('../pages/NewThreadPage.vue'),
    meta: upsertPageMeta,
  },
  {
    path: '/definition/:id/history',
    name: 'VersionHistory',
    component: () => import('../pages/VersionHistory.vue'),
    props: true,
    meta: { requiresAuth: true, fullHeight: true },
  },
  {
    path: '/user/:username',
    name: 'UserProfile',
    component: () => import('../pages/ProfilePage.vue'),
    props: true,
  }, // Note: Same component as /profile
  {
    path: '/users',
    name: 'UserList',
    component: () => import('../pages/UserList.vue'),
    meta: { requiresAuth: true, fullHeight: true },
  },
  {
    path: '/languages',
    name: 'LanguageList',
    component: () => import('../pages/LanguageList.vue'),
  },
  {
    path: '/language/:id',
    name: 'LanguageProfile',
    component: () => import('../pages/LanguageProfilePage.vue'),
  },
  {
    path: '/export',
    name: 'DictionaryExport',
    component: () => import('../pages/DictionaryExport.vue'),
    meta: { requiresAuth: true },
  },
  {
    path: '/export/search',
    name: 'SearchExport',
    component: () => import('../pages/SearchExport.vue'),
    meta: { requiresAuth: true },
  },
  {
    path: '/definitions/export-pairs',
    name: 'ExportPairs',
    component: () => import('../pages/ExportPairs.vue'),
  },
  {
    path: '/export/cached',
    name: 'CachedExports',
    component: () => import('../pages/CachedExports.vue'),
  },
  {
    path: '/learn',
    name: 'LearnAlias',
    redirect: (to) => ({
      path: to.path.replace(/\/learn\/?$/, '/lingo/courses'),
      query: to.query,
      hash: to.hash,
    }),
  },
  {
    path: '/collections',
    name: 'CollectionList',
    component: () => import('../pages/CollectionList.vue'),
    meta: { alwaysShowScrollbar: true, fullHeight: true },
    beforeEnter: (to) => {
      if (to.query.view !== 'my') return true
      const query = { ...to.query }
      delete query.view
      return {
        path: to.path.replace(/\/collections\/?$/, '/library'),
        query,
        replace: true,
      }
    },
  },
  {
    path: '/library',
    name: 'Library',
    component: () => import('../pages/LibraryPage.vue'),
    meta: { alwaysShowScrollbar: true, requiresAuth: true, fullHeight: true },
  },
  {
    path: '/collections/:id',
    name: 'CollectionDetail',
    component: () => import('../pages/CollectionDetail.vue'),
    meta: { fullHeight: true },
    props: (route) => ({
      collectionId: route.params.id,
    }),
  },
  {
    path: '/reactions',
    name: 'Reactions',
    redirect: (to) => {
      const raw = String(to.query.tab || '')
      const tab =
        raw === 'votes'
          ? 'votes'
          : raw === 'reactions'
            ? 'reactions'
            : raw === 'bookmarked' || raw === 'bookmarks'
              ? 'bookmarked'
              : 'profile'
      return {
        path: to.path.replace(/\/reactions\/?$/, '/mi'),
        query: { ...to.query, tab },
      }
    },
  },
  {
    path: '/user/:username/activity',
    name: 'UserActivity',
    component: () => import('../pages/UserContributions.vue'),
    meta: { fullHeight: true },
    props: true,
  },
  {
    path: '/confirm-email',
    name: 'ConfirmEmail',
    component: () => import('../pages/EmailConfirmation.vue'),
  },
  {
    path: '/collections/:collectionId/flashcards',
    name: 'FlashcardCollection',
    component: () => import('../pages/FlashcardCollectionView.vue'),
    meta: { scrollMainToTopOnNavigate: true, fullHeight: true },
    props: (route) => ({
      collectionId: route.params.collectionId,
    }),
  },
  {
    path: '/collections/:collectionId/tiktoknu',
    name: 'CollectionTiktoknu',
    component: () => import('../pages/TiktoknuPage.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      contentTopPaddingMainOnly: true,
    },
    props: (route) => ({
      collectionId: route.params.collectionId,
    }),
  },
  {
    path: '/collections/:collectionId/flashcards/study',
    name: 'FlashcardStudy',
    component: () => import('../pages/FlashcardStudyView.vue'),
    meta: { hideFooter: true, hideFab: true },
  },
  {
    path: '/collections/:collectionId/lingo/study',
    name: 'LingoStudy',
    component: () => import('../pages/LingoStudyView.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    // The classic levels page is deprecated: levels are managed in the flashcard list
    // (course order with level headings). `?level=` / `?focusLevelId=` become `#level-<id>`.
    path: '/collections/:collectionId/levels',
    name: 'FlashcardLevels',
    redirect: (to) => {
      const { level, focusLevelId, ...query } = to.query
      const id = [level, focusLevelId].flat().find((v) => v != null && /^\d+$/.test(String(v)))
      return {
        path: to.path.replace(/\/levels\/?$/, '/flashcards'),
        query,
        hash: id ? `#level-${id}` : to.hash,
      }
    },
  },
  {
    path: '/collections/:collectionId/custom-text-bulk',
    name: 'CollectionCustomTextBulk',
    component: () => import('../pages/CollectionCustomTextBulk.vue'),
    meta: { hideFooter: true, hideFab: true, fullHeight: true },
    props: (route) => ({
      collectionId: route.params.collectionId,
    }),
  },
  {
    path: '/collections/:collectionId/lingo/levels',
    name: 'LingoLevels',
    component: () => import('../pages/LingoLevels.vue'),
    props: true,
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    // Bare course URL (with or without trailing slash) → its levels page.
    path: '/collections/:collectionId/lingo',
    name: 'LingoCourseRoot',
    redirect: (to) => ({
      path: to.path.replace(/\/lingo\/?$/, '/lingo/levels'),
      query: to.query,
      hash: to.hash,
    }),
  },
  {
    path: '/lingo/courses',
    name: 'LingoCourses',
    component: () => import('../pages/LingoCourses.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    path: '/lingo/learn',
    name: 'LingoLearn',
    component: () => import('../pages/LingoLearn.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    path: '/lingo/leaderboard',
    name: 'LingoLeaderboard',
    component: () => import('../pages/LingoLeaderboard.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    path: '/lingo/quests',
    name: 'LingoQuests',
    component: () => import('../pages/LingoQuests.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    path: '/lingo/shop',
    name: 'LingoShop',
    component: () => import('../pages/LingoShop.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    path: '/lingo/login',
    name: 'LingoLogin',
    component: () => import('../pages/LingoLogin.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    path: '/lingo/signup',
    name: 'LingoSignup',
    component: () => import('../pages/LingoSignup.vue'),
    meta: {
      hideTopBar: true,
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      lingoShell: true,
    },
  },
  {
    path: '/change-password',
    name: 'ChangePassword',
    component: () => import('../pages/ChangePassword.vue'),
    meta: { requiresAuth: true },
  },
  {
    path: '/paypal/return',
    name: 'PaypalReturn',
    component: () => import('../pages/PaypalReturn.vue'),
    meta: { requiresAuth: true },
  },
  {
    path: '/balance',
    name: 'Balance',
    component: () => import('../pages/PaymentPage.vue'),
    meta: { requiresAuth: true },
  },
  {
    path: '/bulk-import',
    name: 'BulkImport',
    component: () => import('../pages/BulkImportDefinitions.vue'),
    meta: {
      requiresAuth: true,
      requiredPermissions: ['bulk_import'],
    },
  },
  {
    path: '/bulk-import/clients',
    name: 'BulkImportClients',
    component: () => import('../pages/BulkImportClients.vue'),
    meta: {
      requiresAuth: true,
      requiredPermissions: ['bulk_import'],
    },
  },
  {
    path: '/ko-zehe-sarji',
    name: 'AprilFools',
    component: () => import('../pages/AprilFools.vue'),
  },
  {
    path: '/assistant',
    name: 'AssistantChat',
    component: () => import('../pages/AssistantChat.vue'),
    meta: {
      hideFooter: true,
      hideFab: true,
      fullHeight: true,
      contentTopPaddingMainOnly: true,
    },
  },
  // Private Messaging Routes
  {
    path: '/messages',
    name: 'Messages',
    component: () => import('../pages/messaging/MessagesPage.vue'),
    meta: { requiresAuth: true },
  },
  {
    path: '/messages/:threadId',
    name: 'Chat',
    component: () => import('../pages/messaging/ChatPage.vue'),
    meta: {
      requiresAuth: true,
      fullHeight: true,
      hideFooter: true,
      hideFab: true,
      contentTopPaddingMainOnly: true,
    },
    props: (route) => ({
      threadId: parseInt(route.params.threadId as string),
    }),
  },
  {
    path: '/messages/new',
    name: 'NewChat',
    component: () => import('../pages/messaging/NewChatPage.vue'),
    meta: { requiresAuth: true },
  },
  {
    path: '/call/:callId',
    name: 'VideoCall',
    component: () => import('../pages/messaging/CallPage.vue'),
    meta: { requiresAuth: true },
    props: (route) => ({
      callId: route.params.callId as string,
    }),
  },
  // NotFound route must be last among base routes to catch all unmatched paths within a locale
  {
    path: '/:pathMatch(.*)*',
    name: 'NotFound',
    component: () => import('../pages/NotFound.vue'),
  },
]

// Generate locale-specific routes
const localeRoutes = supportedLocales.flatMap((locale) =>
  baseRoutes.map((route) => {
    if (route.name?.toString().endsWith(`-${locale}`)) {
      throw new Error(`Route name conflict: ${route.name as string}`)
    }
    return {
      ...route,
      path: `/${locale}${route.path}`, // This will correctly create /en/:pathMatch(.*)* for NotFound
      name: `${String(route.name)}-${locale}`,
      props: route.props,
    }
  })
) as Array<RouteRecordRaw>

export const setupRouterGuards = (router: Router, isClient: boolean) => {
  router.beforeEach(async (to: RouteLocationNormalized, from: RouteLocationNormalized) => {
    const wikiTitle = typeof to.params.title === 'string' ? to.params.title : undefined
    if (
      typeof to.name === 'string' &&
      to.name.startsWith('WikiArticle-') &&
      wikiTitle?.includes(' ')
    ) {
      return {
        name: to.name,
        params: { ...to.params, title: wikiTitle.replace(/ /g, '_') },
        query: to.query,
        hash: to.hash,
        replace: true,
      }
    }

    const baseToName = typeof to.name === 'string' ? to.name.split('-')[0] : undefined

    if (to.query.redirect_loop) {
      if (baseToName === 'Login') {
        // Already in a redirect loop trying to reach Login.
        // Navigate to Login but clear the flag to break the loop.
        const newQuery = { ...to.query }
        delete newQuery.redirect_loop
        return { name: to.name, params: to.params, query: newQuery, replace: true }
      }
      // For other routes with redirect_loop, go to root.
      return '/'
    }

    if (isClient) {
      const authRoutes = ['Login', 'Signup', 'ResetPassword', 'ConfirmEmail']
      const isNotFoundRoute = baseToName === 'NotFound'
      const routeRequiresAuth = to.matched.some((record: RouteRecord) => record.meta.requiresAuth)

      // Session check (may refresh the token) only blocks navigation to auth-only routes.
      if (
        routeRequiresAuth &&
        !(await checkAuthStateForGuard()) &&
        baseToName &&
        !authRoutes.includes(baseToName) &&
        !isNotFoundRoute && // Do not redirect from NotFound page
        routeRequiresAuth // Only redirect if route requires auth
      ) {
        sessionStorage.setItem('redirectPath', to.fullPath)

        // Extract locale from the 'to' route's path
        const pathSegments = to.path.split('/')
        let targetLocale: SupportedLocale = defaultLocale // Default if extraction fails or not a locale path

        // pathSegments[0] is an empty string due to the leading slash (e.g., "/ru/profile" -> ["", "ru", "profile"])
        if (
          pathSegments.length > 1 &&
          supportedLocales.includes(pathSegments[1] as SupportedLocale)
        ) {
          targetLocale = pathSegments[1] as SupportedLocale
        }

        return {
          name: `Login-${targetLocale}`,
          query: { redirect_loop: from.name ? '1' : undefined },
        }
      }
    }
  })
}

// Export the routes array with a root redirect and locale-specific routes
export const routes: Array<RouteRecordRaw> = [
  {
    // Redirect root to default locale (client-side fallback; nginx should handle this with 302)
    path: '/',
    redirect: () => {
      const storedLocale =
        typeof window !== 'undefined'
          ? (localStorage.getItem('selectedLocale') as SupportedLocale | null)
          : null
      const preferredLocale =
        storedLocale && supportedLocales.includes(storedLocale) ? storedLocale : defaultLocale
      return `/${preferredLocale}`
    },
  },
  {
    path: '/oauth/:provider',
    name: 'OAuthCallback',
    component: () => import('../pages/OAuthCallbackPage.vue'),
    meta: { authFullBleed: true, hideTopBar: true, hideFooter: true },
  },
  ...localeRoutes, // Locale-specific routes, including localized NotFound (e.g., /en/:pathMatch(.*)*)
  {
    // This is the VERY LAST route.
    // It catches paths that were not matched by localeRoutes (e.g., /foo/bar, or /unsupportedlocale/baz)
    // and redirects them to a path prefixed with the preferred/default locale.
    // This ensures any valid-looking path eventually gets a locale prefix and is re-evaluated.
    // If it's still not found after prefixing, the NotFound-<locale> route from localeRoutes will handle it.
    path: '/:pathMatch(.*)*',
    redirect: (to) => {
      const path = to.path.replace(/^\/+/g, '') // Full path without leading slash

      const storedLocale =
        typeof window !== 'undefined'
          ? (localStorage.getItem('selectedLocale') as SupportedLocale | null)
          : null
      const preferredLocale =
        storedLocale && supportedLocales.includes(storedLocale) ? storedLocale : defaultLocale

      return `/${preferredLocale}/${path}`
    },
  },
]
