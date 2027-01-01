<template>
  <div
    v-if="views.length"
    class="ui-view-selector btn-group-forced flex max-w-full !p-0 !my-0"
    role="group"
    :aria-label="label"
  >
    <Button
      v-for="view in views"
      :key="view.key"
      :variant="active === view.key ? 'neutral' : 'toolbar'"
      class="ui-btn--group-item flex-1 focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:ring-blue-500"
      :aria-pressed="active === view.key"
      @click="emit('select', view.key)"
    >
      {{ view.label }}
    </Button>
  </div>
</template>

<script setup lang="ts">
import { Button } from '@packages/ui'

defineProps<{
  label: string
  active: string
  views: { key: string; label: string }[]
}>()
const emit = defineEmits<{ select: [key: string] }>()
</script>
