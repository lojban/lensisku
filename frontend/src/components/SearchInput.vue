<script setup lang="ts">
import { Loader2, X } from '@lucide/vue'
import { useI18n } from 'vue-i18n'
import { computed, ref, useAttrs, type PropType } from 'vue'
import { IconButtonGhost, Input, Select } from '@packages/ui'
import { normalizeSearchQuery } from '@/utils/searchQueryUtils'

const { t } = useI18n()
const attrs = useAttrs()

const props = defineProps({
  alwaysShowClear: Boolean,
  maxlength: { type: Number, default: undefined },
  ariaLabel: { type: String, default: '' },
  modelValue: {
    type: String,
    default: '',
  },
  isLoading: {
    type: Boolean,
    default: false,
  },
  placeholder: {
    type: String,
    default: '',
  },
  showSearchIcon: {
    type: Boolean,
    default: false,
  },
  /** Optional mode select value (v-model) */
  modeValue: {
    type: String,
    default: '',
  },
  /** Options for the mode selector: { value, label, icon? } */
  modeOptions: {
    type: Array as PropType<{ value: string; label: string; icon?: unknown }[]>,
    default: () => [],
  },
  /** Placeholder shown when no mode is selected */
  selectPlaceholder: {
    type: String,
    default: '',
  },
  /** Whether an addon is joined to the right of the input (removes right radius) */
  joinedRight: {
    type: Boolean,
    default: false,
  },
})

const emit = defineEmits(['update:modelValue', 'update:modeValue', 'clear', 'search'])

const hasModes = computed(() => props.modeOptions.length > 0)
const joinedLeft = computed(() => props.modeOptions.length > 0)
const joinedRight = computed(() => props.joinedRight)

const selectOptions = computed(() =>
  props.modeOptions.map((m) => ({ value: m.value, label: m.label, icon: m.icon }))
)

const query = computed({
  get: () => props.modelValue,
  set: (value: string) => emit('update:modelValue', normalizeSearchQuery(value) as string),
})

const showClear = computed(() => props.alwaysShowClear || query.value.length > 0)

const mode = computed({
  get: () => props.modeValue,
  set: (value: string | number) => emit('update:modeValue', String(value)),
})

function onKeyup(e: KeyboardEvent) {
  if (e.key === 'Enter') {
    emit('search', { query: query.value, mode: mode.value })
  }
}

function onClear(event: MouseEvent) {
  if (props.alwaysShowClear && event.currentTarget instanceof HTMLElement) {
    // Let the native change event commit before clearing the model.
    blur()
    event.currentTarget.blur()
  }
  if (query.value) query.value = ''
  emit('clear')
}

const inputRef = ref<InstanceType<typeof Input> | null>(null)

function focus() {
  inputRef.value?.focus()
}

function blur() {
  inputRef.value?.input?.blur()
}

defineExpose({ focus, blur })
</script>

<template>
  <div class="relative flex w-full min-w-0" :class="attrs.class">
    <div v-if="hasModes" class="shrink-0">
      <Select
        id="search-mode"
        v-model="mode"
        :options="selectOptions"
        :placeholder="selectPlaceholder"
        select-class="input-field rounded-r-none h-10 py-0 pr-8 text-sm bg-gray-50"
      />
    </div>
    <div class="relative flex-1 min-w-0">
      <Input
        ref="inputRef"
        v-model="query"
        type="text"
        enterkeyhint="search"
        data-live-search
        :maxlength="maxlength"
        :placeholder="placeholder"
        :aria-label="ariaLabel || placeholder"
        :search-icon="showSearchIcon"
        input-class="input-field w-full min-w-0 h-10 transition-colors focus:!z-auto"
        :class="{
          'rounded-l-none': joinedLeft,
          'rounded-r-none': joinedRight,
          '!pr-10': showClear || isLoading,
        }"
        @keyup.enter="onKeyup"
      />
      <!-- Soft fade into trailing padding/icons so long placeholders don’t hard-clip -->
      <div
        v-if="!query"
        class="search-input-placeholder-fade"
        :class="{
          'rounded-r-none': joinedRight,
          'search-input-placeholder-fade--trailing': showClear || isLoading,
        }"
        aria-hidden="true"
      />
      <div class="absolute right-1 top-1/2 z-10 -translate-y-1/2 flex items-center gap-1">
        <Loader2
          v-if="isLoading"
          class="h-4 w-4 text-blue-500 animate-spin shrink-0"
          aria-hidden="true"
        />
        <IconButtonGhost
          v-else-if="showClear"
          :title="t('components.searchInput.clearAria')"
          class="!h-8 !w-8"
          compact
          :aria-label="t('components.searchInput.clearAria')"
          @mousedown="!query && $event.preventDefault()"
          @click="onClear"
        >
          <X class="h-4 w-4" />
        </IconButtonGhost>
      </div>
    </div>
  </div>
</template>
