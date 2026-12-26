<template>
  <fieldset class="min-w-0">
    <legend class="mb-2 text-sm font-medium text-gray-700">
      {{ t('dictionaryExport.formatLabel') }}
    </legend>
    <div class="flex flex-wrap gap-2">
      <label
        v-for="format in exportFormats"
        :key="format"
        class="relative flex min-h-11 flex-[1_1_28%] cursor-pointer items-center justify-center rounded-lg border px-1 text-sm font-semibold focus-within:ring-2 focus-within:ring-nav-link focus-within:ring-offset-2 sm:basis-0"
        :class="
          selected === format
            ? 'border-nav-link bg-nav-link/5 text-nav-link'
            : 'border-gray-200 text-gray-700 hover:border-nav-link'
        "
      >
        <input
          v-model="selected"
          type="radio"
          name="format"
          :value="format"
          class="absolute inset-0 h-full w-full cursor-pointer opacity-0"
          aria-describedby="format-help"
        />
        {{ t(`dictionaryExport.formats.${format}.label`) }}
      </label>
    </div>
    <p id="format-help" class="mt-2 min-h-10 text-sm text-gray-600 sm:min-h-5">
      {{ t(`dictionaryExport.formats.${selected}.description`) }}
    </p>
  </fieldset>
</template>
<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { exportFormats, type ExportFormat } from '@/utils/exportFormat'
const selected = defineModel<ExportFormat>({ required: true })
const { t } = useI18n()
</script>
