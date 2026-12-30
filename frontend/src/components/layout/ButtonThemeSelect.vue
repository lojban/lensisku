<template>
  <NavPreferenceSelect
    v-if="!inline"
    :model-value="buttonTheme"
    :label="t('buttonTheme.label')"
    :options="options"
    @update:model-value="onTheme"
  >
    <Palette class="size-4" aria-hidden="true" />
  </NavPreferenceSelect>
  <div v-else class="nav-select nav-select-inline w-max max-w-full shrink-0">
    <Select
      searchable
      class="w-max max-w-full"
      :search-placeholder="t('filters.searchOptions')"
      :empty-filter-label="t('filters.noMatches')"
      :model-value="buttonTheme"
      :label="t('buttonTheme.label')"
      :options="options"
      select-class="input-field nav-select-field !w-max max-w-full"
      @update:model-value="onTheme"
    />
    <Palette class="nav-select-icon" aria-hidden="true" />
  </div>
</template>

<script setup lang="ts">
import { Palette } from '@lucide/vue'
import { computed } from 'vue'
import NavPreferenceSelect from './NavPreferenceSelect.vue'
import { Select } from '@packages/ui'
import { useI18n } from 'vue-i18n'

import { useButtonTheme, type ButtonThemeId } from '@/composables/useButtonTheme'

defineProps({
  /** Hug the label. The default fills a nav cell. */
  inline: { type: Boolean, default: false },
})

const { t } = useI18n()
const { buttonTheme, setButtonTheme } = useButtonTheme()

function onTheme(value: unknown) {
  if (value === 'aqua' || value === 'flat') setButtonTheme(value as ButtonThemeId)
}
const options = computed(() => [
  { value: 'aqua', label: t('buttonTheme.aqua') },
  { value: 'flat', label: t('buttonTheme.flat') },
])
</script>
