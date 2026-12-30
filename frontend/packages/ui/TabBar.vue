<template>
  <nav class="ui-tab-bar" :aria-label="label">
    <slot />
  </nav>
</template>

<script setup lang="ts">
defineProps<{ label: string }>()
</script>
