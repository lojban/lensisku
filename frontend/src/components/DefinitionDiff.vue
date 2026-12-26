<template>
  <div v-if="visibleDiffChanges.length" class="mt-3 space-y-3 border-l-4 border-blue-200 pl-4">
    <template v-for="diffChange in visibleDiffChanges" :key="diffChange.field">
      <div v-if="diffFieldHasVisibleContent(diffChange)" class="space-y-1">
        <div class="text-xs font-medium text-gray-500">
          {{ formatFieldName(diffChange.field) }}:
        </div>
        <!-- Image diff: show the image safely -->
        <template v-if="diffChange.field === 'image'">
          <div
            v-if="diffChange.change_type === 'added' && diffChange.image_url"
            class="bg-green-50 p-2 rounded text-sm"
          >
            <img
              :src="diffChange.image_url"
              :alt="t('components.recentChangeItem.imageAdded')"
              class="max-h-40 max-w-full object-contain rounded"
              loading="lazy"
            />
          </div>
          <div
            v-else-if="diffChange.change_type === 'removed'"
            class="bg-red-50 text-red-700 p-2 rounded text-sm"
          >
            {{ t('components.recentChangeItem.imageRemoved') }}
          </div>
        </template>
        <template v-else-if="isPlainTextField(diffChange.field)">
          <template v-if="diffChange.change_type === 'modified'">
            <!-- A previously empty field has nothing removed: skip the empty red box. -->
            <div
              v-if="hasDiffContent(diffChange.old_value)"
              class="bg-red-50 p-2 rounded text-sm mb-1 whitespace-pre-wrap"
            >
              {{ diffChange.old_value }}
            </div>

            <div
              v-if="hasDiffContent(diffChange.new_value)"
              class="bg-green-50 p-2 rounded text-sm whitespace-pre-wrap"
            >
              {{ diffChange.new_value }}
            </div>
          </template>
          <template v-else-if="hasDiffContent(diffChange.new_value || diffChange.old_value)">
            <div
              :class="{
                'bg-green-50 text-green-800': diffChange.change_type === 'added',
                'bg-red-50 text-red-800': diffChange.change_type === 'removed',
              }"
              class="p-2 rounded text-sm whitespace-pre-wrap"
            >
              {{ diffChange.new_value || diffChange.old_value }}
            </div>
          </template>
        </template>
        <template v-else>
          <template v-if="diffChange.change_type === 'modified'">
            <!-- A previously empty field has nothing removed: skip the empty red box. -->
            <div
              v-if="hasDiffContent(diffChange.old_value)"
              class="bg-red-50 p-2 rounded text-sm mb-1"
            >
              <LazyMathJax
                :eager="eager"
                :source-tag="sourceTag"
                :content="diffChange.old_value ?? ''"
                :enable-markdown="true"
              />
            </div>

            <div
              v-if="hasDiffContent(diffChange.new_value)"
              class="bg-green-50 p-2 rounded text-sm"
            >
              <LazyMathJax
                :eager="eager"
                :source-tag="sourceTag"
                :content="diffChange.new_value ?? ''"
                :enable-markdown="true"
              />
            </div>
          </template>
          <template v-else-if="hasDiffContent(diffChange.new_value || diffChange.old_value)">
            <div
              :class="{
                'bg-green-50 text-green-800': diffChange.change_type === 'added',
                'bg-red-50 text-red-800': diffChange.change_type === 'removed',
              }"
              class="p-2 rounded text-sm"
            >
              <LazyMathJax
                :eager="eager"
                :source-tag="sourceTag"
                :content="diffChange.new_value || diffChange.old_value || ''"
                :enable-markdown="true"
              />
            </div>
          </template>
        </template>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, type PropType } from 'vue'
import { useI18n } from 'vue-i18n'
import LazyMathJax from '@/components/LazyMathJax.vue'

export type DiffChange = {
  field: string
  old_value?: string | null
  new_value?: string | null
  change_type: string
  image_url?: string | null
}

const props = defineProps({
  eager: Boolean,
  changes: {
    type: Array as PropType<DiffChange[] | undefined>,
    default: undefined,
  },
  sourceTag: {
    type: String,
    default: '',
  },
})

const { t } = useI18n()

const formatFieldName = (field: string) => {
  const fallback = field
    .split('_')
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join(' ')
  return t(`components.recentChangeItem.fields.${field}`, fallback)
}

const hasDiffContent = (value: unknown) => {
  if (value == null) return false
  if (typeof value === 'string') return value.trim() !== ''
  if (Array.isArray(value)) return value.length > 0
  return true
}

const diffFieldHasVisibleContent = (diffChange: DiffChange) => {
  if (!diffChange) return false
  if (diffChange.field === 'image') {
    return diffChange.change_type === 'added'
      ? Boolean(diffChange.image_url)
      : diffChange.change_type === 'removed'
  }
  return hasDiffContent(diffChange.old_value) || hasDiffContent(diffChange.new_value)
}

const visibleDiffChanges = computed(() =>
  Array.isArray(props.changes) ? props.changes.filter(diffFieldHasVisibleContent) : []
)

// Fields whose values are plain text — render as text only (no markdown/linkification)
const isPlainTextField = (field: string) =>
  field === 'gloss_keywords' ||
  field === 'place_keywords' ||
  field === 'rafsi' ||
  field === 'language'
</script>
