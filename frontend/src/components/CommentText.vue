<template>
  <LazyMathJax
    :content="header ? content : commentMarkdown(content)"
    enable-markdown
    :allow-break-tags="!header"
  />
</template>

<script setup lang="ts">
import { commentMarkdown } from '@/utils/commentMarkdown'
import LazyMathJax from './LazyMathJax.vue'

// Only body text uses the stored <br> markers.
defineProps<{ content: string; header?: boolean }>()
</script>
