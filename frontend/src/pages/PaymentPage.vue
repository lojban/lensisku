<template>
  <div class="mx-auto w-full max-w-lg rounded-lg bg-white p-4 shadow-md sm:p-6">
    <h1 class="text-xl font-bold leading-tight sm:text-2xl">{{ t('payment.title') }}</h1>
    <div class="mt-4 rounded-lg bg-gray-50 p-3">
      <div v-if="balanceError" class="flex min-h-[3.25rem] items-center gap-2" role="alert">
        <p class="min-w-0 flex-1 text-sm leading-4 text-red-700">
          {{ t('payment.loadBalanceError') }}
        </p>
        <Button
          type="button"
          class="!h-11 !w-11 shrink-0 !p-0"
          variant="neutral-slate"
          :aria-label="t('payment.retry')"
          @click="fetchBalance"
          ><RefreshCw class="h-5 w-5" aria-hidden="true"
        /></Button>
      </div>
      <template v-else>
        <h2 class="text-sm font-medium text-gray-700">{{ t('payment.currentBalance') }}</h2>
        <p class="break-all text-2xl font-semibold tabular-nums" aria-live="polite">
          {{ balance === null ? '—' : '$' + (balance / 100).toFixed(2) }}
        </p>
      </template>
    </div>

    <div class="mt-4">
      <label for="top-up" class="mb-1 block text-sm font-medium text-gray-700">{{
        t('payment.amountLabel')
      }}</label>
      <Input
        id="top-up"
        v-model="amount"
        type="number"
        inputmode="decimal"
        min="1"
        step="0.01"
        required
        :disabled="busy || unconfirmed"
        aria-describedby="top-up-help"
        :aria-invalid="cents === null"
        input-class="w-full rounded-lg border px-3 py-2 text-base focus:ring-2 focus:ring-blue-500"
        :placeholder="t('payment.amountPlaceholder')"
      />
      <div id="top-up-help" class="mt-2 min-h-12 text-sm leading-5">
        <p v-if="success" role="status" class="text-green-600 text-sm">
          {{ t('payment.paymentSuccess') }}
        </p>
        <p v-else-if="error" role="alert" class="text-red-700">{{ error }}</p>
        <p v-else-if="busy || loading" role="status" class="text-gray-600">{{ t('loading') }}</p>
        <p v-else-if="cents === null" class="text-red-700">{{ t('payment.invalidAmount') }}</p>
        <p v-else class="text-gray-600">{{ t('payment.minAmount') }}</p>
      </div>
    </div>
    <Button
      v-if="sdkError"
      class="!min-h-11 w-full"
      type="button"
      variant="neutral-slate"
      @click="reloadCheckout"
      >{{ t('payment.retry') }}</Button
    >
    <div v-show="!unconfirmed && !sdkError" ref="checkout" class="w-full min-h-12" />
  </div>
</template>

<script setup lang="ts">
import { RefreshCw } from '@lucide/vue'
import { Button, Input } from '@packages/ui'
import { loadScript, type PayPalButtonsComponent } from '@paypal/paypal-js'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'

import { capturePaymentOrder, createPaymentOrder, getBalance } from '@/api'
import { useSeoHead } from '@/composables/useSeoHead'
import { topUpCents } from '@/utils/payment'

const { t } = useI18n()
useSeoHead({ title: t('payment.title'), robots: 'noindex, nofollow' })

const amount = ref('1.00')
const cents = computed(() => topUpCents(amount.value))
const balance = ref<number | null>(null)
const balanceError = ref(false)
const success = ref(false)
const loading = ref(true)
const sdkError = ref(false)
const busy = ref(false)
const unconfirmed = ref(false)
const error = ref('')
const checkout = ref<HTMLElement | null>(null)
let buttons: PayPalButtonsComponent | undefined
let pendingId: string | null = null
let setEnabled: ((enabled: boolean) => Promise<void>) | undefined
let balanceRequest = 0

async function fetchBalance() {
  const request = ++balanceRequest
  try {
    const { data } = await getBalance()
    if (request !== balanceRequest) return
    if (!Number.isSafeInteger(data.balance_cents) || data.balance_cents < 0) throw new Error()
    balance.value = data.balance_cents
    balanceError.value = false
  } catch {
    if (request !== balanceRequest) return
    balance.value = null
    balanceError.value = true
  }
}

function resetOrder() {
  pendingId = null
  busy.value = false
}

function updateButton() {
  setEnabled?.(cents.value !== null && !unconfirmed.value).catch(() => {
    error.value = t('payment.paypalError')
  })
}

watch(amount, () => {
  success.value = false
  if (!sdkError.value && !unconfirmed.value) error.value = ''
  updateButton()
})

function reloadCheckout() {
  window.location.reload()
}

async function initializePayPal() {
  try {
    const paypal = await loadScript({
      clientId: import.meta.env.VITE_PAYPAL_CLIENT_ID,
      currency: 'USD',
      disableFunding: 'card,venmo',
      enableFunding: 'paylater',
    })
    if (!checkout.value) return
    if (!paypal?.Buttons) throw new Error()
    buttons = paypal.Buttons({
      style: { layout: 'vertical', color: 'blue', shape: 'rect', label: 'paypal' },
      onInit(_data, actions) {
        setEnabled = (enabled) => (enabled ? actions.enable() : actions.disable())
        updateButton()
      },
      onClick(_data, actions) {
        return busy.value || cents.value === null || unconfirmed.value
          ? actions.reject()
          : actions.resolve()
      },
      async createOrder() {
        if (busy.value || cents.value === null || unconfirmed.value) throw new Error()
        busy.value = true
        success.value = false
        error.value = ''
        try {
          const { data } = await createPaymentOrder(cents.value)
          if (typeof data.id !== 'string' || !data.id) throw new Error()
          pendingId = data.id
          return data.id
        } catch {
          resetOrder()
          error.value = t('payment.paymentError')
          throw new Error()
        }
      },
      async onApprove({ orderID }) {
        if (!pendingId || pendingId !== orderID) {
          resetOrder()
          error.value = t('payment.paypalError')
          return
        }
        pendingId = null
        try {
          const { data } = await capturePaymentOrder(orderID)
          if (data.id !== orderID) throw new Error()
          success.value = true
        } catch {
          unconfirmed.value = true
          error.value = t('payment.unconfirmed')
        } finally {
          busy.value = false
          await fetchBalance()
        }
      },
      onCancel: resetOrder,
      onError() {
        resetOrder()
        if (!error.value) error.value = t('payment.paypalError')
      },
    })
    await buttons.render(checkout.value)
  } catch {
    sdkError.value = true
    error.value = t('payment.loadSDKError')
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  void fetchBalance()
  void initializePayPal()
})
onBeforeUnmount(() => {
  void buttons?.close().catch(() => {})
})
</script>
