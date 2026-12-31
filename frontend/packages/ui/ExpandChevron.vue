<template>
  <span class="inline-flex shrink-0" :class="{ 'chevron-pulse': pulse && !expanded }">
    <ChevronDown
      class="size-full transition-transform duration-200 motion-reduce:transition-none"
      :class="{ 'rotate-180': expanded }"
      aria-hidden="true"
    />
  </span>
</template>

<script setup lang="ts">
import { ChevronDown } from '@lucide/vue'

defineProps<{ expanded: boolean; pulse: boolean }>()
</script>

<style scoped>
.chevron-pulse {
  color: var(--chevron-pulse-color, rgb(8 145 178));
}

@media (prefers-reduced-motion: no-preference) {
  .chevron-pulse {
    animation: chevronPulse 1.2s ease-in-out infinite;
  }
}

@keyframes chevronPulse {
  0%,
  100% {
    opacity: 0.45;
    transform: scale(1);
  }

  50% {
    opacity: 1;
    transform: scale(1.28);
  }
}
</style>
