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
    :class="{ 'public-domain-notice--fab sm:!pr-20': !route.meta.hideFab }"
    role="note"
  >
    <p class="public-domain-notice__text">
      {{ $t('footer.publicDomainNotice') }}
    </p>
  </aside>
</template>

<style>
@media (max-width: 639px) {
  aside.public-domain-notice {
    margin-top: 0.5rem;
    padding: 0.375rem 0.5rem;
  }

  .feed-page__column > .public-domain-notice {
    margin-inline: -0.75rem;
    width: auto;
  }

  .public-domain-notice > .public-domain-notice__text {
    line-height: 1.3;
    text-wrap: pretty;
  }

  /* Keep the last line above the fixed 48px button and its 16px bottom inset.
     The docked pager already accounts for 32px of that space. */
  .public-domain-notice--fab {
    margin-bottom: 4rem;
  }

  .feed-page:has(.feed-page__pagination) .public-domain-notice--fab {
    margin-bottom: 2rem;
  }

  /* Move the clearance below the notice instead of reserving it twice. */
  .page-fab-clearance:has(+ .public-domain-notice) {
    padding-bottom: 0;
  }
}
</style>
