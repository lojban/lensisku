<template>
  <div class="auth-page-shell">
    <AuthFormCard class="ui-window auth-window">
      <h1 class="auth-form-title ui-window-title">{{ t('loginPage.title') }}</h1>

      <form class="w-full space-y-6" @submit.prevent="performLogin">
        <div>
          <label for="username" class="mb-1 block text-sm font-medium text-gray-700">{{
            t('loginPage.usernameLabel')
          }}</label>
          <div class="relative">
            <Input
              id="username"
              v-model="username"
              type="text"
              required
              class="input-field h-10 w-full pl-3 pr-10 text-base"
              :disabled="isLoading"
              :placeholder="t('loginPage.usernamePlaceholder')"
            />
            <User class="input-field-trailing-icon" aria-hidden="true" />
          </div>
        </div>

        <div>
          <label for="password" class="mb-1 block text-sm font-medium text-gray-700">{{
            t('loginPage.passwordLabel')
          }}</label>
          <div class="relative">
            <Input
              id="password"
              v-model="password"
              :type="showPassword ? 'text' : 'password'"
              required
              autocomplete="current-password"
              class="input-field h-10 w-full pl-3 pr-10 text-base"
              :disabled="isLoading"
              :placeholder="t('loginPage.passwordPlaceholder')"
            />
            <IconButtonGhost
              class="input-field-password-toggle"
              :aria-label="showPassword ? t('loginPage.hidePassword') : t('loginPage.showPassword')"
              :aria-pressed="showPassword"
              :disabled="isLoading"
              @click="showPassword = !showPassword"
            >
              <Eye v-if="!showPassword" class="h-5 w-5 shrink-0" aria-hidden="true" />
              <EyeOff v-else class="h-5 w-5 shrink-0" aria-hidden="true" />
            </IconButtonGhost>
          </div>
        </div>

        <div>
          <Button
            variant="warning-orange"
            size="lg"
            type="submit"
            class="w-full"
            :loading="isLoading"
            :disabled="isLoading"
          >
            <template #icon> <KeyRound class="h-6 w-6 shrink-0" /> </template>
            {{ isLoading ? t('loginPage.authenticating') : t('loginPage.loginButton') }}
          </Button>
        </div>
      </form>

      <AlertComponent v-if="formError" role="alert" type="error" class="mt-4 w-full break-words">
        {{ formError }}
      </AlertComponent>

      <p class="mt-4 w-full text-center text-sm text-gray-600">
        <RouterLink
          to="/reset-password"
          class="font-medium text-blue-600 underline-offset-2 hover:text-blue-800 hover:underline"
        >
          {{ t('loginPage.forgotPasswordLink') }}
        </RouterLink>
      </p>

      <p class="mt-4 w-full text-center text-sm text-gray-600">
        {{ t('loginPage.noAccountPrompt') }}
        <RouterLink
          to="/signup"
          class="font-medium text-blue-600 underline-offset-2 hover:text-blue-800 hover:underline"
        >
          {{ t('loginPage.signUpLink') }}
        </RouterLink>
      </p>

      <SocialLoginButtons />
    </AuthFormCard>
  </div>
</template>

<script setup lang="ts">
import { User, Eye, EyeOff, KeyRound } from '@lucide/vue'

import { AuthFormCard, Button, IconButtonGhost, Input } from '@packages/ui'
import { ref, onBeforeMount } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'

import { login } from '@/api'
import { useAuth } from '@/composables/useAuth'
import { isAuthRedirect } from '@/composables/useSocialLogin'
import AlertComponent from '@/components/AlertComponent.vue'
import { useSeoHead } from '@/composables/useSeoHead'
import SocialLoginButtons from '@/components/SocialLoginButtons.vue'

const username = ref('')
const password = ref('')
const showPassword = ref(false)
const isLoading = ref(false)
const router = useRouter()
const auth = useAuth()
const formError = ref('')
const { t } = useI18n()

useSeoHead({ title: t('loginPage.title'), robots: 'noindex, nofollow' })

function finishLogin() {
  sessionStorage.removeItem('redirectPath')
  // Reuse the existing entry so Back does not land on the same page twice.
  if (router.options.history.state.back === returnPath) return router.back()
  return router.replace(returnPath)
}

// Vue Router records the previous in-app URL on this history entry.
// A protected destination takes precedence over the page that linked to it.
let returnPath = '/'
onBeforeMount(async () => {
  const { loginTarget, back } = router.options.history.state
  const target = loginTarget ?? back
  if (
    typeof target === 'string' &&
    target.startsWith('/') &&
    !target.startsWith('//') &&
    !isAuthRedirect(target)
  ) {
    returnPath = target
  }
  // Social login leaves the app, so the callback needs a copy.
  sessionStorage.setItem('redirectPath', returnPath)
  if (await auth.checkAuthStatus()) await finishLogin()
})

const performLogin = async () => {
  formError.value = ''
  isLoading.value = true
  try {
    const response = await login({
      username_or_email: username.value,
      password: password.value,
    })
    if (response.data.access_token) {
      auth.login(response.data.access_token, response.data.refresh_token, username.value)
      await finishLogin()
    }
  } catch (err) {
    if (err.response?.status === 429) {
      formError.value = t('loginPage.rateLimitError')
    } else if (err.response?.data?.error_description) {
      formError.value = err.response.data.error_description
    } else if (typeof err.response?.data === 'string' && err.response.data) {
      formError.value = err.response.data
    } else {
      formError.value = t('loginPage.loginError')
    }
  } finally {
    isLoading.value = false
  }
}
</script>
