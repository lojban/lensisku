<template>
  <NavPreferenceSelect
    v-if="!inline"
    :model-value="locale"
    :label="t('nav.languages')"
    :options="options"
    @update:model-value="switchLocale"
  >
    <Languages class="size-4" aria-hidden="true" />
  </NavPreferenceSelect>
  <div v-else class="nav-select nav-select-inline w-max max-w-full shrink-0">
    <Select
      searchable
      class="w-max max-w-full"
      :search-placeholder="t('filters.searchLanguages')"
      :empty-filter-label="t('filters.noMatches')"
      :model-value="locale"
      :label="t('nav.languages')"
      :options="options"
      select-class="input-field nav-select-field !w-max max-w-full"
      @change="onSelectChange"
    />
    <Languages class="nav-select-icon" aria-hidden="true" />
  </div>
</template>

<script setup lang="ts">
import { Languages } from '@lucide/vue'
import { computed } from 'vue'
import NavPreferenceSelect from './NavPreferenceSelect.vue'
import { Select } from '@packages/ui'
import { useI18n } from 'vue-i18n'

import { localeNativeName } from '@/config/locales'
import { useSwitchLocale } from '@/composables/useSwitchLocale'

defineProps({
  /** Hug the label. The default fills a nav cell. */
  inline: { type: Boolean, default: false },
})

const { t } = useI18n()
const { locale, availableLocales, switchLocale, onSelectChange } = useSwitchLocale()
const options = computed(() =>
  availableLocales.map((loc) => ({ value: loc, label: localeNativeName(loc) }))
)
</script>
