<template>
  <Button
    v-if="auth.state.isLoggedIn"
    :variant="toolbar ? 'toolbar' : 'toggle'"
    :aria-pressed="isSubscribed"
    :title="alertLabel"
    size="md"
    :class="[toolbar ? '' : isSubscribed ? 'active' : 'inactive', isLoading ? 'cursor-wait' : '']"
    :disabled="isLoading"
    @click="toggleSubscription"
  >
    <BellRing v-if="isSubscribed" class="h-4 w-4" aria-hidden="true" />
    <BellOff v-else class="h-4 w-4" aria-hidden="true" />
    <span :class="{ 'sr-only md:not-sr-only': compact }">{{ alertLabel }}</span>
  </Button>
</template>

<script setup lang="ts">
import { Button } from '@packages/ui'
import { BellOff, BellRing } from '@lucide/vue'
import { computed, ref, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'

import { getSubscriptionState, subscribeToValsi, unsubscribeFromValsi } from '@/api'

const { t } = useI18n()

const props = defineProps({
  compact: Boolean,
  toolbar: Boolean,
  valsiId: {
    type: Number,
    required: true,
  },
  auth: {
    type: Object,
    required: true,
  },
})

const isSubscribed = ref(false)
const alertLabel = computed(() =>
  isSubscribed.value
    ? t('components.subscriptionControls.gettingAlerts')
    : t('components.subscriptionControls.notGettingAlerts')
)
const isLoading = ref(false)
const error = ref(null)

const fetchState = async () => {
  if (!props.auth.state.isLoggedIn) return

  try {
    const response = await getSubscriptionState(props.valsiId)
    isSubscribed.value = response.data.is_subscribed
  } catch {
    error.value = t('components.subscriptionControls.loadError')
  }
}

const alertTriggers = ['comment', 'definition', 'edit']

const toggleSubscription = async () => {
  isLoading.value = true
  error.value = null

  try {
    if (isSubscribed.value) {
      await Promise.all(
        alertTriggers.map((trigger) => unsubscribeFromValsi(props.valsiId, trigger))
      )
      isSubscribed.value = false
    } else {
      await Promise.all(alertTriggers.map((trigger) => subscribeToValsi(props.valsiId, trigger)))
      isSubscribed.value = true
    }
  } catch {
    error.value = isSubscribed.value
      ? t('components.subscriptionControls.unsubscribeError')
      : t('components.subscriptionControls.subscribeError')
  } finally {
    isLoading.value = false
  }
}

onMounted(fetchState)
</script>
