<template>
  <!-- renderMailContent sanitizes the parsed Markdown and mail HTML. -->
  <!-- eslint-disable-next-line vue/no-v-html -->
  <div :class="{ 'mail-card-content': preview }" v-html="renderMailContent(content, searchTerm)" />
</template>

<script setup lang="ts">
import { renderMailContent } from '@/utils/renderMailContent'

defineProps<{ content: string; searchTerm?: string; preview?: boolean }>()
</script>

<style scoped>
.mail-card-content {
  min-width: 0;
  max-width: 100%;
  overflow-wrap: anywhere;
  font-family: inherit;
}

.mail-card-content :deep(p) {
  margin: 0.75em 0;
}

.mail-card-content :deep(a) {
  color: #2563eb;
  text-decoration: underline;
  overflow-wrap: anywhere;
}

.mail-card-content :deep(blockquote) {
  margin: 0.75em 0;
  border-left: 3px solid #d1d5db;
  padding-left: 0.75rem;
  color: #4b5563;
}

.mail-card-content :deep(ul),
.mail-card-content :deep(ol) {
  margin: 0.75em 0;
  padding-left: 1.5rem;
}

.mail-card-content :deep(pre),
.mail-card-content :deep(code) {
  max-width: 100%;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  word-break: break-word;
}

.mail-card-content :deep(pre) {
  overflow-x: auto;
}

.mail-card-content :deep(img) {
  max-width: 100%;
  max-height: 12rem;
  object-fit: contain;
}
</style>
