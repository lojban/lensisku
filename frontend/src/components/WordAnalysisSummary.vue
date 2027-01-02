<template>
  <AlertComponent type="info" class="word-analysis" role="status">
    <div :class="{ 'word-analysis__fields': recommended }">
      <dl class="min-w-0">
        <dt class="text-xs">{{ t('upsertDefinition.detectedTypeLabel') }}</dt>
        <dd class="mt-1 font-semibold [overflow-wrap:anywhere]">{{ tm('wordTypes')[wordType] }}</dd>
      </dl>
      <div v-if="recommended" class="word-analysis__recommendation">
        <dl class="min-w-0 flex-1">
          <dt class="text-xs">{{ t('upsertDefinition.recommendedWordLabel') }}</dt>
          <dd class="mt-1 font-semibold [overflow-wrap:anywhere]">{{ recommended }}</dd>
        </dl>
        <Button class="shrink-0" variant="toolbar" type="button" @click="emit('accept')">
          <ArrowRight class="h-4 w-4 shrink-0" :stroke-width="2.5" aria-hidden="true" />
          {{ t('upsertDefinition.useThisButton') }}
        </Button>
      </div>
    </div>
  </AlertComponent>
</template>

<script setup lang="ts">
import { ArrowRight } from '@lucide/vue'
import { Button } from '@packages/ui'
import { useI18n } from 'vue-i18n'
import AlertComponent from '@/components/AlertComponent.vue'

defineProps<{ wordType: string; recommended: string }>()
const emit = defineEmits(['accept'])
const { t, tm } = useI18n()
</script>

<style scoped>
.word-analysis {
  container-type: inline-size;
}

.word-analysis__fields {
  @apply grid items-center gap-4;
  grid-template-columns: minmax(0, 1fr) minmax(0, 2fr);
}

.word-analysis__recommendation {
  @apply flex items-center gap-3 border-l border-blue-200 pl-4;
}

@container (width < 30rem) {
  .word-analysis__fields {
    @apply grid-cols-1 gap-3;
  }

  .word-analysis__recommendation {
    @apply border-l-0 border-t pl-0 pt-3;
  }
}
</style>
