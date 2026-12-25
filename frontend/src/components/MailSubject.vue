<template>
  <LazyMathJax
    :content="content"
    enable-markdown
    :search-term="searchTerm"
    curly-link-class="underline text-pink-600 hover:text-pink-800"
  />
</template>

<script setup lang="ts">
import LazyMathJax from './LazyMathJax.vue'

defineProps<{ content: string; searchTerm?: string }>()
</script>
