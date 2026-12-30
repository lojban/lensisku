<template>
  <div class="ui-tab-button" :class="{ 'ui-tab-button--active': active }">
    <RouterLink
      :to="to"
      :aria-current="active ? 'page' : 'false'"
      class="ui-tab-button-link ui-choice-link"
      :title="label"
    >
      <component :is="icon" v-if="icon" aria-hidden="true" class="size-5 shrink-0 lg:hidden" />
      <span :class="icon ? 'sr-only lg:not-sr-only lg:truncate' : 'truncate'">{{ label }}</span>
      <span v-if="count !== undefined" class="ui-tab-count" :class="{ invisible: count === '' }">{{
        count
      }}</span>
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
          <ChevronDown class="size-4" aria-hidden="true" />
        </button>
      </template>
      <slot name="menu" />
    </ToolbarSelectDropdown>
  </div>
</template>

<script setup lang="ts">
import type { Component } from 'vue'
import { RouterLink, type RouteLocationRaw } from 'vue-router'
import { ChevronDown } from '@lucide/vue'
import ToolbarSelectDropdown from './ToolbarSelectDropdown.vue'

defineProps<{
  to: RouteLocationRaw
  label: string
  active: boolean
  icon?: Component
  /** Pass a formatted count, an empty string to reserve space, or omit the badge. */
  count?: string
  menuLabel?: string
}>()
</script>
