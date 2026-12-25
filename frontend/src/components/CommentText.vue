<template>
  <LazyMathJax :content="content" enable-markdown :allow-break-tags="!header" />
</template>

<script setup lang="ts">
import LazyMathJax from './LazyMathJax.vue'

// Only body text uses the stored <br> markers.
defineProps<{ content: string; header?: boolean }>()
</script>
