<template>
  <Button type="button" variant="toolbar" :title="t('filters.resetAllFilters')">
    <span class="text-xs">{{ t('filters.resetAllFilters') }}</span>
  </Button>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { Button } from '@packages/ui'

const { t } = useI18n()
</script>
