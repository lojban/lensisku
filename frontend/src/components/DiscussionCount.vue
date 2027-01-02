<template>
  <span
    v-if="count && count > 0"
    class="inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full bg-black/10 px-1 text-xs font-semibold leading-none tabular-nums ring-1 ring-inset ring-black/15"
  >
    {{ count }}
  </span>
</template>

<script setup lang="ts">
defineProps<{ count?: number }>()
</script>
