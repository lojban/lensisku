<template>
  <div class="auth-glass-page-shell">
    <AuthGlassCard>
      <div v-if="!sessionId" class="w-full space-y-6">
        <h1 class="auth-glass-title mb-5">{{ t('passwordReset.resetTitle') }}</h1>

        <form class="space-y-6 w-full" @submit.prevent="requestPasswordReset">
          <div>
            <label for="email" class="block text-sm font-medium text-blue-700">{{
              t('passwordReset.emailLabel')
            }}</label>
            <div class="relative">
              <Input
                id="email"
                v-model="email"
                type="email"
                required
                class="input-field w-full h-10 pl-3 pr-10"
                :disabled="isLoading"
                :placeholder="t('passwordReset.emailPlaceholder')"
              />
              <Mail class="input-field-trailing-icon" aria-hidden="true" />
            </div>
          </div>
          <Button
            variant="neutral-slate"
            type="submit"
            class="auth-form-wide-submit"
            :disabled="isLoading || !email"
          >
            <template v-if="isLoading">
              <Loader2 class="animate-spin -ml-1 mr-3 h-5 w-5 text-white" />
              {{ t('passwordReset.sendingRequest') }}
            </template>
            <template v-else> {{ t('passwordReset.requestButton') }} </template>
          </Button>
        </form>
        <!-- Error Display -->
        <AlertComponent v-if="error" role="alert" type="error" class="mt-4 break-words">
          {{ error.message }}
        </AlertComponent>
        <!-- Success Message -->
        <AlertComponent v-if="requestSent" type="success" role="status" class="mt-4">
          {{ t('passwordReset.requestSentSuccess') }}
        </AlertComponent>
      </div>
      <!-- Reset Password Form -->
      <div v-else class="w-full">
        <h1 class="auth-glass-title mb-5">{{ t('passwordReset.setNewPasswordTitle') }}</h1>

        <form class="space-y-6 w-full" @submit.prevent="resetPassword">
          <div>
            <label for="newPassword" class="block text-sm font-medium text-blue-700">{{
              t('passwordReset.newPasswordLabel')
            }}</label>
            <div class="relative">
              <Input
                id="newPassword"
                v-model="newPassword"
                type="password"
                required
                class="input-field w-full h-10 pl-3 pr-10"
                :disabled="isLoading"
                :placeholder="t('passwordReset.newPasswordPlaceholder')"
              />
              <Key class="input-field-trailing-icon" aria-hidden="true" />
            </div>
          </div>

          <div>
            <label for="confirmPassword" class="block text-sm font-medium text-blue-700">{{
              t('passwordReset.confirmPasswordLabel')
            }}</label>
            <div class="relative">
              <Input
                id="confirmPassword"
                v-model="confirmPassword"
                type="password"
                required
                class="input-field w-full h-10 pl-3 pr-10"
                :disabled="isLoading"
                :placeholder="t('passwordReset.confirmPasswordPlaceholder')"
              />
              <Key class="input-field-trailing-icon" aria-hidden="true" />
            </div>
          </div>

          <div
            v-if="showValidationErrors"
            class="mt-4 p-3 bg-yellow-50 border border-yellow-200 text-yellow-800 rounded-md"
          >
            <p class="font-medium mb-1">{{ t('passwordReset.validationErrorTitle') }}</p>

            <ul class="list-disc list-inside">
              <li
                v-for="validationError in passwordValidationErrors"
                :key="validationError"
                class="text-sm"
              >
                {{ validationError }}
              </li>
            </ul>
          </div>
          <Button
            variant="neutral-slate"
            type="submit"
            class="auth-form-wide-submit"
            :disabled="isLoading || !isValidPasswordReset"
          >
            <template v-if="isLoading">
              <Loader2 class="animate-spin -ml-1 mr-3 h-5 w-5 text-white" />
              {{ t('passwordReset.resettingPassword') }}
            </template>
            <template v-else> {{ t('passwordReset.resetPasswordButton') }} </template>
          </Button>
        </form>
        <!-- Error Display -->
        <AlertComponent v-if="error" role="alert" type="error" class="mt-4 break-words">{{
          error.message
        }}</AlertComponent>
        <!-- Success Message -->
        <div
          v-if="resetSuccess"
          class="w-full mt-4 p-3 bg-emerald-100 border border-emerald-200 text-emerald-700 rounded-md text-center"
        >
          {{ t('passwordReset.resetSuccess') }}
          <RouterLink to="/login" class="text-green-700 hover:text-green-800 font-medium">
            {{ t('passwordReset.loginLink') }}
          </RouterLink>
          .
        </div>
      </div>
      <!-- Back to Login Link -->
      <p class="text-sm text-white text-center w-full">
        <RouterLink to="/login" class="font-medium text-blue-900 hover:text-blue-700">
          {{ t('passwordReset.backToLogin') }}
        </RouterLink>
      </p>
    </AuthGlassCard>
  </div>
</template>

<script setup lang="ts">
import { Loader2, Key, Mail } from '@lucide/vue'
import { ref, computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'

import {
  requestPasswordReset as apiRequestPasswordReset,
  restorePassword as apiRestorePassword,
} from '@/api'
import AlertComponent from '@/components/AlertComponent.vue'
import { AuthGlassCard, Button, Input } from '@packages/ui'
import { useSeoHead } from '@/composables/useSeoHead'

const route = useRoute()
const router = useRouter()
const { t } = useI18n()

const email = ref('')
const newPassword = ref('')
const confirmPassword = ref('')
const error = ref(null)
const isLoading = ref(false)
const requestSent = ref(false)
const resetSuccess = ref(false)

// Get session_id and token from URL if they exist
const sessionId = ref(route.query.session_id || '')
const token = ref(route.query.token || '')

const isValidPasswordReset = computed(() => {
  return (
    newPassword.value &&
    confirmPassword.value &&
    newPassword.value === confirmPassword.value &&
    newPassword.value.length >= 8
  )
})

const passwordValidationErrors = computed(() => {
  const errors = []

  if (newPassword.value === '' && confirmPassword.value === '') return errors
  if (!newPassword.value) {
    errors.push(t('passwordReset.validationErrors.required'))
  } else {
    if (newPassword.value.length < 8) {
      errors.push(t('passwordReset.validationErrors.length'))
    }
  }

  if (!confirmPassword.value) {
    errors.push(t('passwordReset.validationErrors.confirmationRequired'))
  } else if (newPassword.value !== confirmPassword.value) {
    errors.push(t('passwordReset.validationErrors.match'))
  }

  return errors
})

const showValidationErrors = computed(() => {
  return (newPassword.value || confirmPassword.value) && passwordValidationErrors.value.length > 0
})

const requestPasswordReset = async () => {
  try {
    isLoading.value = true
    error.value = null

    const response = await apiRequestPasswordReset(email.value)

    if (response.data.success) {
      requestSent.value = true
      email.value = ''
    } else {
      error.value = { message: response.data.message }
    }
  } catch (err) {
    if (err.response?.status === 429) {
      error.value = { message: t('passwordReset.rateLimitError') }
    } else {
      error.value = {
        message: err.response?.data?.message || t('passwordReset.requestFailedError'),
      }
    }
  } finally {
    isLoading.value = false
  }
}

const resetPassword = async () => {
  if (!isValidPasswordReset.value) {
    error.value = { message: t('passwordReset.invalidResetDataError') }
    return
  }

  try {
    isLoading.value = true
    error.value = null

    const response = await apiRestorePassword({
      token: token.value,
      session_id: sessionId.value,
      new_password: newPassword.value,
    })

    if (response.data.success) {
      resetSuccess.value = true
      // Redirect to login after 2 seconds
      setTimeout(() => {
        router.push('/login')
      }, 2000)
    } else {
      error.value = { message: response.data.message }
    }
  } catch (err) {
    if (err.response?.status === 400) {
      error.value = { message: t('passwordReset.invalidTokenError') }
    } else {
      const msg = err.response?.data?.error_description ?? err.response?.data?.error
      error.value = { message: msg || t('passwordReset.resetFailedError') }
    }
  } finally {
    isLoading.value = false
  }
}

useSeoHead({
  robots: 'noindex, nofollow',
  title: sessionId.value ? t('passwordReset.setNewPasswordTitle') : t('passwordReset.resetTitle'),
})
</script>
