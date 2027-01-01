<template>
  <FilterPanel class="space-y-2">
    <div class="flex flex-wrap items-center gap-2">
      <div
        v-if="$slots.default"
        class="flex max-w-full items-center gap-2 max-sm:grow max-sm:[&>:first-child]:grow"
      >
        <slot />
      </div>
      <ActivityViewSelector
        class="max-sm:w-full sm:ml-auto"
        :label="label"
        :active="active"
        :views="views"
        @select="emit('select', $event)"
      />
    </div>
    <slot name="hint" />
  </FilterPanel>
</template>

<script setup lang="ts">
import ActivityViewSelector from './ActivityViewSelector.vue'
import FilterPanel from '@/components/FilterPanel.vue'

defineProps<{
  label: string
  active: string
  views: { key: string; label: string }[]
}>()
const emit = defineEmits<{ select: [key: string] }>()
</script>
