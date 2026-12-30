<template>
  <div ref="root" class="nav-select [&>div]:w-full">
    <ToolbarSelectDropdown
      trigger-icon="ellipsis"
      trigger-class="!w-full !text-xs [&>.dropdown-trigger-label]:flex-1"
      :aria-label="label + ' — ' + currentLabel"
    >
      <template #icon><slot /></template>
      <template #label>{{ currentLabel }}</template>
      <div class="nav-preference-options" role="group" :aria-label="label">
        <ToolbarSelectDropdownItem
          v-for="option in options"
          :key="option.value"
          :aria-pressed="option.value === modelValue"
          class="aria-pressed:bg-blue-100 aria-pressed:font-semibold"
          @click="select(option.value)"
        >
          {{ option.label }}
        </ToolbarSelectDropdownItem>
      </div>
    </ToolbarSelectDropdown>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { ToolbarSelectDropdown, ToolbarSelectDropdownItem } from '@packages/ui'

const props = defineProps<{
  label: string
  modelValue: string
  options: { value: string; label: string }[]
}>()
const root = ref<HTMLElement>()
const emit = defineEmits<{ 'update:modelValue': [value: string] }>()
const currentLabel = computed(
  () => props.options.find((option) => option.value === props.modelValue)?.label ?? props.label
)

function select(value: string) {
  root.value?.querySelector('button')?.focus({ preventScroll: true })
  emit('update:modelValue', value)
}
</script>
