<template>
  <FilterPanel class="space-y-2">
    <div class="flex flex-wrap items-center gap-2">
      <div
        v-if="$slots.default"
        class="flex max-w-full items-center gap-2 max-sm:grow max-sm:[&>:first-child]:grow"
      >
        <slot />
      </div>
      <div
        v-if="views.length"
        class="ui-view-selector btn-group-forced flex max-sm:w-full sm:ml-auto !p-0 !my-0"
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
    </div>
    <slot name="hint" />
  </FilterPanel>
</template>

<script setup lang="ts">
import { Button } from '@packages/ui'
import FilterPanel from '@/components/FilterPanel.vue'

defineProps<{
  label: string
  active: string
  views: { key: string; label: string }[]
}>()
const emit = defineEmits<{ select: [key: string] }>()
</script>
