<template>
  <dl class="ui-stat-card min-w-0 rounded-lg border bg-white p-4 shadow-sm" :class="tones[tone]">
    <dt class="text-sm font-medium text-gray-600">{{ label }}</dt>
    <dd class="text-2xl font-bold">{{ value }}</dd>
  </dl>
</template>

<script setup lang="ts">
const tones = {
  blue: 'text-blue-600',
  amber: 'text-yellow-600',
  green: 'text-green-600',
  purple: 'text-purple-600',
}

defineProps<{ label: string; value: number | string; tone: keyof typeof tones }>()
</script>

<style scoped>
html[data-button-theme='aqua'] .ui-stat-card {
  padding: 0;
  overflow-wrap: anywhere;
  border-color: #9da8b5;
  background: repeating-linear-gradient(#fff 0 2px, #f3f6fa 2px 4px);
  box-shadow:
    inset 0 0 4px #364d672b,
    0 1px 2px #142b4533;
}

html[data-button-theme='aqua'] .ui-stat-card dt {
  padding: 0.375rem 1rem;
  border-radius: 0.43rem 0.43rem 0 0;
  background: linear-gradient(#fff, #e8ebef 50%, #d7dce2 51%, #edf0f4);
  box-shadow:
    inset 0 -1px #aab3be,
    0 1px 2px #243a5126;
}

html[data-button-theme='aqua'] .ui-stat-card dd {
  padding: 0.625rem 1rem;
  font-variant-numeric: tabular-nums;
  color: color-mix(in srgb, currentColor 77%, #08172e);
}
</style>
