<template>
  <header class="lingo-study-header-bar">
    <div class="lingo-study-chrome-inner">
      <button
        type="button"
        class="lingo-icon-btn lingo-icon-btn--muted icon-btn-header-back--compact"
        :aria-label="t('flashcardStudy.endSession')"
        @click="$emit('exit')"
      >
        <X class="h-5 w-5" />
      </button>
      <div class="min-w-0 flex-1 pl-2 pr-0 sm:pl-3 sm:pr-0">
        <div
          class="relative h-3 w-full overflow-hidden rounded-full bg-slate-200 sm:h-3.5"
          role="progressbar"
          :aria-valuenow="percentage"
          aria-valuemin="0"
          aria-valuemax="100"
        >
          <div
            class="h-full w-full origin-left rounded-full bg-lingo-green motion-safe:transition-transform motion-safe:duration-300"
            :style="{ transform: `scaleX(${Math.min(100, Math.max(0, percentage)) / 100})` }"
          />
        </div>
      </div>
      <div v-if="$slots.extra" class="flex shrink-0 items-center"><slot name="extra" /></div>
    </div>
  </header>
</template>

<script setup lang="ts">
import { X } from '@lucide/vue'
import { useI18n } from 'vue-i18n'

defineProps({
  percentage: {
    type: Number,
    default: 0,
  },
})

defineEmits(['exit'])

const { t } = useI18n()
</script>
