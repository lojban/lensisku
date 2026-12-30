<template>
  <div class="my-4 flex w-full min-w-0 flex-wrap items-center gap-2">
    <slot name="selector">
      <h2 ref="heading" tabindex="-1" class="source-title mr-auto min-w-0 flex-1">
        <slot name="title" />
      </h2>
    </slot>
    <slot />
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'

const heading = ref<HTMLElement>()
defineExpose({
  focus: () => heading.value?.focus({ preventScroll: true }),
})
</script>
