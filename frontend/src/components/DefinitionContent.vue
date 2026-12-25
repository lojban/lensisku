<template>
  <LazyMathJax
    class="definition-card-content"
    :source-tag="sourceTag"
    :source-lang-id="sourceLangId"
    :content="content"
    :eager="eager"
    enable-markdown
  />
</template>

<script setup lang="ts">
import LazyMathJax from './LazyMathJax.vue'

defineProps<{ eager?: boolean; content: string; sourceTag?: string; sourceLangId?: number }>()
</script>

<style scoped>
.definition-card-content {
  min-width: 0;
  max-width: 100%;
  overflow-wrap: anywhere;
}

.definition-card-content :deep(p) {
  margin: 0.5em 0;
}

.definition-card-content :deep(a) {
  overflow-wrap: anywhere;
}

.definition-card-content :deep(pre),
.definition-card-content :deep(code) {
  max-width: 100%;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  word-break: break-word;
}

.definition-card-content :deep(pre) {
  overflow-x: auto;
}

.definition-card-content :deep(blockquote) {
  margin: 0.75em 0;
  border-left: 3px solid #d1d5db;
  padding-left: 0.75rem;
  color: #4b5563;
}

.definition-card-content :deep(ul),
.definition-card-content :deep(ol) {
  padding-left: 1.5rem;
}
</style>
