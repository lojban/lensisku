<template>
  <div class="call-page h-full flex flex-col bg-gray-900">
    <!-- Call Interface -->
    <div v-if="!active" class="m-auto p-5 text-center text-white">
      <h1 class="text-xl font-semibold">{{ t('messaging.call') }}</h1>
      <p class="my-4">{{ t('messaging.inactive') }}</p>
      <RouterLink
        class="inline-flex min-h-11 items-center underline"
        :to="localePath('/messages')"
        >{{ t('messaging.inbox') }}</RouterLink
      >
    </div>
    <CallInterface v-else :call-id="callId" @call-ended="handleCallEnded" />
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
const { t } = useI18n()
import { useSeoHead } from '@/composables/useSeoHead'

import { useLocalePath } from '@/composables/useLocalePath'
const localePath = useLocalePath()
useSeoHead({ title: () => t('messaging.call'), robots: 'noindex, nofollow' })
import { useRouter } from 'vue-router'
import CallInterface from '@/components/messaging/calling/CallInterface.vue'

interface Props {
  callId: string
}

import { computed } from 'vue'
import { useWebRTC } from '@/services/messaging/WebRTCService'
const props = defineProps<Props>()
const { callState } = useWebRTC()
const active = computed(
  () =>
    callState.call_id === props.callId && ['ringing', 'connected'].includes(callState.call_status)
)

const router = useRouter()

const handleCallEnded = () => {
  router.push(localePath('/messages'))
}
</script>
