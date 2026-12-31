<template>
  <button
    type="button"
    class="dropdown-menu-item group/option flex items-center gap-2 w-full whitespace-nowrap px-3 py-2 text-left text-sm hover:bg-gray-50"
    v-bind="$attrs"
  >
    <slot />
    <Check
      v-if="$attrs['aria-pressed'] != null"
      class="ui-check-indicator invisible ml-auto size-4 shrink-0 group-aria-pressed/option:visible"
      aria-hidden="true"
    />
  </button>
</template>

<script setup lang="ts">
import { Check } from '@lucide/vue'

defineOptions({ inheritAttrs: false })
</script>
