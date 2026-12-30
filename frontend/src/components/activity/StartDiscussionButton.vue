<template>
  <Button
    :tag="inline ? 'button' : 'router-link'"
    :to="inline ? undefined : localePath('/comments/new-thread')"
    variant="toolbar"
    class="shrink-0 max-sm:!h-10 max-sm:!w-10 max-sm:!px-0"
    :aria-label="t('creation.startDiscussion')"
    :title="t('creation.startDiscussion')"
  >
    <MessageCirclePlus class="h-4 w-4" aria-hidden="true" />
    <span class="hidden sm:inline">{{ t('creation.startDiscussion') }}</span>
  </Button>
</template>

<script setup lang="ts">
import { MessageCirclePlus } from '@lucide/vue'
import { Button } from '@packages/ui'
import { useI18n } from 'vue-i18n'
import { useLocalePath } from '@/composables/useLocalePath'

defineProps<{ inline?: boolean }>()
const { t } = useI18n()
const localePath = useLocalePath()
</script>
