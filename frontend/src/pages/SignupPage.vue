<template>
  <div class="auth-page-shell">
    <AuthFormCard class="ui-window auth-window">
      <h1 class="auth-form-title ui-window-title">{{ t('signupPage.title') }}</h1>

      <form class="w-full space-y-6" @submit.prevent="performSignup">
        <div>
          <label for="username" class="mb-1 block text-sm font-medium text-gray-700">{{
            t('signupPage.usernameLabel')
          }}</label>
          <div class="relative">
            <Input
              id="username"
              v-model="username"
              type="text"
              required
              class="input-field w-full text-base h-10 pl-3 pr-10"
              :disabled="isLoading"
            />
            <User class="input-field-trailing-icon" aria-hidden="true" />
          </div>
        </div>

        <div>
          <label for="email" class="mb-1 block text-sm font-medium text-gray-700">{{
            t('signupPage.emailLabel')
          }}</label>
          <div class="relative">
            <Input
              id="email"
              v-model="email"
              type="email"
              required
              class="input-field w-full text-base h-10 pl-3 pr-10"
              :disabled="isLoading"
            />
            <Mail class="input-field-trailing-icon" aria-hidden="true" />
          </div>
        </div>

        <div>
          <label for="password" class="mb-1 block text-sm font-medium text-gray-700">{{
            t('signupPage.passwordLabel')
          }}</label>
          <div class="relative">
            <Input
              id="password"
              v-model="password"
              :type="showPassword ? 'text' : 'password'"
              required
              autocomplete="new-password"
              class="input-field h-10 w-full pl-3 pr-10 text-base"
              :disabled="isLoading"
            />
            <IconButtonGhost
              class="input-field-password-toggle"
              :aria-label="
                showPassword ? t('signupPage.hidePassword') : t('signupPage.showPassword')
              "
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
            variant="palette-teal"
            size="lg"
            type="submit"
            class="w-full"
            :loading="isLoading"
            :disabled="isLoading"
          >
            <template #icon> <Plus class="h-6 w-6 shrink-0" /> </template>
            {{ isLoading ? t('signupPage.creatingAccount') : t('signupPage.createAccountButton') }}
          </Button>
        </div>
      </form>

      <AlertComponent v-if="formError" role="alert" type="error" class="mt-4 w-full break-words">
        {{ formError }}
      </AlertComponent>

      <p class="mt-4 w-full text-center text-sm text-gray-600">
        {{ t('signupPage.haveAccountPrompt') }}
        <RouterLink
          to="/login"
          class="font-medium text-blue-600 underline-offset-2 hover:text-blue-800 hover:underline"
        >
          {{ t('signupPage.loginLink') }}
        </RouterLink>
      </p>

      <SocialLoginButtons />
    </AuthFormCard>
  </div>
</template>

<script setup lang="ts">
import { User, Mail, Eye, EyeOff, Plus } from '@lucide/vue'

import { AuthFormCard, Button, IconButtonGhost, Input } from '@packages/ui'
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'

import { signup } from '@/api'
import { useAuth } from '@/composables/useAuth'
import AlertComponent from '@/components/AlertComponent.vue'
import { useSeoHead } from '@/composables/useSeoHead'
import SocialLoginButtons from '@/components/SocialLoginButtons.vue'

const username = ref('')
const email = ref('')
const password = ref('')
const showPassword = ref(false)
const isLoading = ref(false)
const router = useRouter()
const auth = useAuth()
const formError = ref('')
const { t } = useI18n()

useSeoHead({ title: t('signupPage.title'), robots: 'noindex, nofollow' })

const performSignup = async () => {
  formError.value = ''
  isLoading.value = true
  try {
    const response = await signup({
      username: username.value,
      email: email.value,
      password: password.value,
    })
    if (response.data.token) {
      auth.login(response.data.token, response.data.refresh_token, username.value)
      const redirectPath = sessionStorage.getItem('redirectPath')
      sessionStorage.removeItem('redirectPath')
      router.push(redirectPath || '/')
    }
  } catch (err) {
    if (err.response?.status === 409 || err.response?.data?.error === 'user_exists') {
      formError.value = t('signupPage.userExists')
    } else if (err.response?.data?.error_description) {
      formError.value = err.response.data.error_description
    } else if (err.response?.data?.error) {
      formError.value = err.response.data.error
    } else {
      formError.value = t('signupPage.signupError')
    }
  } finally {
    isLoading.value = false
  }
}
</script>
