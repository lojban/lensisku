<script setup lang="ts">
/**
 * Scroll column for `meta.fullHeight` feed pages. The public-domain notice
 * follows the nonshrinking column, above the docked pager. `hideFooter` hides it.
 */
import PublicDomainNotice from '@/components/PublicDomainNotice.vue'
// A first-load skeleton can be much taller than the final result list.
defineProps<{ noticePending?: boolean }>()
</script>

<template>
  <div class="feed-page__body">
    <div class="flex min-h-full flex-col">
      <div class="feed-page__column mb-auto shrink-0">
        <slot />
      </div>
      <PublicDomainNotice v-if="!noticePending" />
    </div>
  </div>
</template>
