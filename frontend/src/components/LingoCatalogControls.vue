<template>
  <div class="lingo-catalog-controls flex h-10 w-full min-w-0 items-center justify-between gap-2">
    <div
      class="lingo-catalog-tabs w-fit"
      role="tablist"
      :aria-label="t('collectionList.learnDescription')"
    >
      <button
        v-for="seg in segments"
        :key="seg.value"
        type="button"
        role="tab"
        class="lingo-catalog-tabs__tab"
        :class="{ 'lingo-catalog-tabs__tab--active': segment === seg.value }"
        :aria-selected="segment === seg.value"
        :title="seg.label"
        @click="segment = seg.value"
      >
        <component
          :is="seg.value === 'courses' ? GraduationCap : StarsIcon"
          class="catalog-icon size-5"
          aria-hidden="true"
        />
        <span
          ><Check
            v-if="segment === seg.value"
            class="mr-1 inline-block size-3"
            aria-hidden="true"
          />{{ seg.label }}</span
        >
      </button>
    </div>

    <!-- Fixed 40×40 slot: unmounting the sort control on Collections caused header CLS. -->
    <div class="flex h-10 w-10 shrink-0 items-center justify-center">
      <ToolbarSelectDropdown
        v-if="segment === 'courses'"
        :aria-label="selectedSortLabel"
        trigger-icon="ellipsis"
      >
        <template #trigger="{ open }">
          <button
            type="button"
            class="lingo-icon-btn lingo-icon-btn--muted"
            :aria-label="selectedSortLabel"
            aria-haspopup="menu"
            :aria-expanded="open"
          >
            <ArrowUpDown class="h-5 w-5" aria-hidden="true" />
          </button>
        </template>
        <ToolbarSelectDropdownItem
          v-for="opt in sortOptions"
          :key="opt.value"
          :aria-pressed="sortBy === opt.value"
          :class="{ 'bg-green-50 text-green-700': sortBy === opt.value }"
          @click="sortBy = opt.value"
        >
          {{ opt.label }}
        </ToolbarSelectDropdownItem>
      </ToolbarSelectDropdown>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowUpDown, Check, GraduationCap } from '@lucide/vue'
import { StarsIcon, ToolbarSelectDropdown, ToolbarSelectDropdownItem } from '@packages/ui'

const { t } = useI18n()
const segment = defineModel<string>('segment', { required: true })
const sortBy = defineModel<string>('sortBy', { required: true })
const segments = computed(() => [
  { value: 'courses', label: t('collectionList.catalogCourses') },
  { value: 'collections', label: t('collectionList.catalogCollections') },
])
const sortOptions = computed(() => [
  { value: 'recently_studied', label: t('collectionList.sortRecentlyStudied') },
  { value: 'active_week', label: t('collectionList.sortActiveWeek') },
  { value: 'active_month', label: t('collectionList.sortActiveMonth') },
  { value: 'active_all', label: t('collectionList.sortActiveAll') },
  { value: 'newest', label: t('collectionList.sortNewest') },
])
const selectedSortLabel = computed(() =>
  `${t('sort.sortByLabel')} ${
    sortOptions.value.find((o) => o.value === sortBy.value)?.label ?? ''
  }`.trim()
)
</script>

<style scoped>
.lingo-catalog-controls {
  container-type: inline-size;
}
.catalog-icon {
  display: none;
}
@container (width < 300px) {
  .lingo-catalog-tabs__tab {
    padding-inline: 0.25rem;
    font-size: 0.6875rem;
    letter-spacing: normal;
  }
}
@container (width < 225px) {
  .lingo-catalog-tabs__tab {
    padding-inline: 0.625rem;
  }
  .catalog-icon {
    display: block;
  }
  .lingo-catalog-tabs__tab span {
    @apply sr-only;
  }
}
</style>
