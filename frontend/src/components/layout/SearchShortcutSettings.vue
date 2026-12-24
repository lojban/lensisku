<template>
  <details class="nav-menu-grid__full min-w-0 rounded-lg bg-slate-50 p-3 text-sm">
    <summary class="flex cursor-pointer items-center gap-2 text-slate-600 hover:text-blue-700">
      <Keyboard class="h-5 w-5" />{{ t('quickSearch.shortcut') }}
      <span class="ml-auto text-xs">{{ hint || t('quickSearch.off') }}</span
      ><ChevronDown class="h-4 w-4" />
    </summary>
    <div class="mt-3 flex flex-wrap gap-2">
      <select
        v-model="mode"
        class="min-w-0 flex-1 rounded-lg border bg-white p-2"
        :aria-label="t('quickSearch.shortcut')"
      >
        <option value="off">{{ t('quickSearch.off') }}</option>
        <option value="primary">{{ primary }}K</option>
        <option value="s">S</option>
        <option value="/">/</option>
        <option value="custom">{{ t('quickSearch.custom') }} ({{ primary }}Shift)</option>
      </select>
      <select
        v-if="mode === 'custom'"
        v-model="letter"
        class="rounded-lg border bg-white p-2"
        :aria-label="t('quickSearch.custom')"
      >
        <option v-for="key in 'abcdefghijklmnopqrstuvwxyz'" :key="key" :value="key">
          {{ key.toUpperCase() }}
        </option>
      </select>
    </div>
    <p v-if="mode !== 'off'" class="mt-2 text-xs text-slate-600">
      {{ t('quickSearch.warning') }}
    </p>
    <label class="mt-4 block text-slate-600"
      >{{ t('quickSearch.browser') }}
      <input
        readonly
        class="mt-2 w-full rounded-lg border bg-white p-2 font-mono text-xs"
        :value="templateUrl"
        @focus="selectUrl"
      />
    </label>
  </details>
</template>
<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ChevronDown, Keyboard } from '@lucide/vue'
import { useI18n } from 'vue-i18n'
import { useLocalePath } from '@/composables/useLocalePath'
import { useSearchShortcut } from '@/composables/useSearchShortcut'

const { t } = useI18n()
const localePath = useLocalePath()
const { mode, letter, hint, primary } = useSearchShortcut()
const origin = ref('')
const templateUrl = computed(() => origin.value + localePath('/') + '?mode=dictionary&q=%s')
function selectUrl(event: FocusEvent) {
  ;(event.target as HTMLInputElement).select()
}

onMounted(() => {
  origin.value = location.origin
})
</script>
<style scoped>
details[open] summary svg:last-child {
  transform: rotate(180deg);
}
</style>
