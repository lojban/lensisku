<script setup lang="ts">
/**
 * Scroll column for `meta.fullHeight` feed pages. The public-domain notice
 * is the last child; `hideFooter` hides it.
 */
import PublicDomainNotice from '@/components/PublicDomainNotice.vue'
// A first-load skeleton can be much taller than the final result list.
defineProps<{ noticePending?: boolean }>()
</script>

<template>
  <div class="feed-page__body">
    <div class="feed-page__column">
      <slot />
      <PublicDomainNotice v-if="!noticePending" />
    </div>
  </div>
</template>
