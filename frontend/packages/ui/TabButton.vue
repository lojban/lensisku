<template>
  <div class="ui-tab-button" :class="{ 'ui-tab-button--active': active }">
    <RouterLink
      :to="to"
      :aria-current="active ? 'page' : 'false'"
      class="ui-tab-button-link ui-choice-link flex-row justify-start min-[400px]:justify-center max-lg:gap-2 max-lg:px-2 min-[400px]:max-[540px]:gap-1 min-[400px]:max-[540px]:px-1 max-[479px]:text-[11px]"
      :title="label"
    >
      <component
        :is="icon"
        v-if="icon"
        aria-hidden="true"
        class="size-5 shrink-0 max-[479px]:size-4 lg:hidden"
      />
      <span class="flex min-w-0 flex-col items-start min-[400px]:items-center lg:flex-row lg:gap-1">
        <span class="max-w-full truncate">{{ label }}</span>
        <span
          v-if="count !== undefined"
          class="ui-tab-count shrink-0 max-[479px]:w-[7ch] max-[479px]:text-[11px]"
          :aria-hidden="count === ''"
          :class="{
            'skeleton-pulse bg-slate-200': count === '' && countLoading,
            invisible: count === '' && !countLoading,
          }"
          >{{ count }}</span
        >
      </span>
    </RouterLink>
    <ToolbarSelectDropdown v-if="$slots.menu">
      <template #trigger="{ open }">
        <button
          type="button"
          class="ui-tab-button-menu"
          :aria-label="menuLabel ?? label"
          aria-haspopup="menu"
          :aria-expanded="open"
        >
          <ExpandChevron
            class="size-4"
            :class="{ '[--chevron-pulse-color:currentColor]': active }"
            :expanded="open"
            pulse
          />
        </button>
      </template>
      <slot name="menu" />
    </ToolbarSelectDropdown>
  </div>
</template>

<script setup lang="ts">
import type { Component } from 'vue'
import { RouterLink, type RouteLocationRaw } from 'vue-router'
import ExpandChevron from './ExpandChevron.vue'
import ToolbarSelectDropdown from './ToolbarSelectDropdown.vue'

defineProps<{
  to: RouteLocationRaw
  label: string
  active: boolean
  icon?: Component
  /** Pass a formatted count, an empty string to reserve space, or omit the badge. */
  count?: string
  countLoading?: boolean
  menuLabel?: string
}>()
</script>
