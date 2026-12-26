<script setup lang="ts">
import { User } from '@lucide/vue'
import { useI18n } from 'vue-i18n'

import { Button } from '@packages/ui'
import { useLocalePath } from '@/composables/useLocalePath'
import { useSeoHead } from '@/composables/useSeoHead'

const { t } = useI18n()
const localePath = useLocalePath()
useSeoHead({ title: t('paypalReturn.title'), robots: 'noindex, nofollow' })
</script>

<template>
  <div class="mx-auto w-full max-w-lg rounded-lg bg-white p-4 shadow-md sm:p-6">
    <h1 class="text-xl font-bold sm:text-2xl">{{ t('paypalReturn.title') }}</h1>

    <div class="mt-4 space-y-4 text-gray-700">
      <p>{{ t('paypalReturn.thankYou') }}</p>

      <p>{{ t('paypalReturn.viewDetails') }}</p>

      <div class="grid gap-3">
        <Button tag="router-link" :to="localePath('/balance')" variant="insert" size="lg">
          {{ t('payment.currentBalance') }}
        </Button>
        <Button
          tag="router-link"
          :to="localePath('/profile')"
          variant="neutral-slate"
          size="lg"
          class="inline-flex items-center gap-2 rounded-md px-2 py-2.5"
        >
          <template #icon> <User class="h-5 w-5 shrink-0" /> </template>
          {{ t('paypalReturn.goToProfile') }}
        </Button>
      </div>
    </div>
  </div>
</template>
