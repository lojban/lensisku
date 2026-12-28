<script setup lang="ts">
/**
 * Legal fine print. Shown at the end of page content when the route does not set `hideFooter`.
 */
import { computed } from 'vue'
import { useRoute } from 'vue-router'

const route = useRoute()
const visible = computed(() => !route.meta.hideFooter)
</script>

<template>
  <aside
    v-if="visible"
    class="public-domain-notice"
    :class="{ 'public-domain-notice--fab': !route.meta.hideFab }"
    role="note"
  >
    <p class="public-domain-notice__text">
      {{ $t('footer.publicDomainNotice') }}
    </p>
  </aside>
</template>

<style>
/* Extend the stripes beyond centered columns without widening the scrollable area. */
aside.public-domain-notice {
  margin-top: 0.5rem;
  padding-inline: 0;
  border-image: repeating-linear-gradient(#f8f8f8, #f8f8f8 4px, #fff 4px, #fff 8px) 0 fill / 0 / 0
    100vw;
}

.public-domain-notice > .public-domain-notice__text {
  max-width: 56rem;
  margin-inline: auto;
  padding-inline: 0.75rem;
}

@media (min-width: 640px) {
  .public-domain-notice--fab > .public-domain-notice__text {
    padding-right: 5rem;
  }
}

@media (max-width: 639px) {
  aside.public-domain-notice {
    padding-block: 0.375rem;
  }

  .public-domain-notice > .public-domain-notice__text {
    padding-inline: 0.5rem;
    line-height: 1.3;
    text-wrap: pretty;
  }

  /* Keep the clearance inside the background. The pager supplies at least 32px. */
  aside.public-domain-notice--fab {
    padding-bottom: 4.25rem;
  }

  .feed-page:has(.feed-page__pagination) .public-domain-notice--fab {
    padding-bottom: 2.25rem;
  }
  /* Move the clearance below the notice instead of reserving it twice. */
  .page-fab-clearance:has(+ .public-domain-notice) {
    padding-bottom: 0;
  }
}
</style>
