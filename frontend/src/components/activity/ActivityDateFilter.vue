<template>
  <Button
    variant="toolbar"
    class="shrink-0 !px-2 sm:!px-3"
    :class="{ 'ring-2 ring-blue-500': from || until }"
    aria-haspopup="dialog"
    :aria-label="label"
    :title="label"
    @click="open"
  >
    <CalendarDays class="h-4 w-4" aria-hidden="true" />
    <span class="max-sm:text-xs">{{ t('listing.dates') }}</span>
    <span v-if="from || until" class="hidden md:inline">{{ summary }}</span>
  </Button>
  <Teleport to="body">
    <dialog
      ref="dialog"
      class="ui-window m-auto w-[calc(100%-1rem)] max-w-[22rem] max-h-[95dvh] rounded-2xl bg-white text-slate-800 shadow-xl backdrop:bg-slate-950/40"
      aria-labelledby="date-title"
      @close="editing = false"
      @click.self="dialog?.close()"
    >
      <form v-if="editing" class="space-y-2 p-3" @submit.prevent="!error && commit(start, end)">
        <h2 id="date-title" class="ui-window-title sr-only">{{ t('listing.dates') }}</h2>
        <div class="grid grid-cols-4 gap-1">
          <button
            v-for="range in presets"
            :key="range.days"
            type="button"
            class="rounded-lg bg-slate-100 py-2 text-xs font-medium hover:bg-blue-100 aria-pressed:bg-blue-200 aria-pressed:text-blue-950 aria-pressed:font-semibold"
            :aria-pressed="start === range.from && end === range.until"
            @click="commit(range.from, range.until)"
          >
            {{ range.days ? t('listing.days', { n: range.days }) : t('listing.anyTime') }}
          </button>
        </div>
        <div class="grid grid-cols-2 gap-2 text-sm">
          <label class="min-w-0"
            >{{ t('listing.from') }}
            <input
              id="activity-from"
              v-model="start"
              type="text"
              autocomplete="off"
              :placeholder="today"
              :aria-invalid="startInvalid"
              class="mt-1 h-9 w-full rounded-lg border border-slate-300 text-center tabular-nums aria-invalid:border-red-600 focus:outline-blue-600"
              @input="syncMonth(($event.target as HTMLInputElement).value)"
            />
          </label>
          <label class="min-w-0"
            >{{ t('listing.until') }}
            <input
              id="activity-until"
              v-model="end"
              type="text"
              autocomplete="off"
              :placeholder="today"
              :aria-invalid="endInvalid || reversed"
              class="mt-1 h-9 w-full rounded-lg border border-slate-300 text-center tabular-nums aria-invalid:border-red-600 focus:outline-blue-600"
              @input="syncMonth(($event.target as HTMLInputElement).value)"
            />
          </label>
        </div>
        <p v-if="error" role="alert" class="text-sm text-red-700">{{ error }}</p>
        <div class="flex items-center justify-between">
          <button
            type="button"
            class="rounded-full p-2 hover:bg-slate-100"
            :aria-label="t('pagination.previous')"
            @click="step(-1)"
          >
            <ChevronLeft class="size-5" />
          </button>
          <strong aria-live="polite">{{
            cursor.toLocaleDateString(locale, { month: 'long', year: 'numeric' })
          }}</strong>
          <button
            type="button"
            class="rounded-full p-2 hover:bg-slate-100"
            :aria-label="t('pagination.next')"
            @click="step(1)"
          >
            <ChevronRight class="size-5" />
          </button>
        </div>
        <div class="grid grid-cols-7 text-center text-sm">
          <span
            v-for="day in days.slice(0, 7)"
            :key="day.date.getDay()"
            class="text-xs text-slate-500"
          >
            {{ day.date.toLocaleDateString(locale, { weekday: 'short' }) }}
          </span>
          <button
            v-for="day in days"
            :key="day.iso"
            type="button"
            class="h-9 rounded-lg tabular-nums hover:bg-blue-100 focus-visible:outline-blue-600 aria-pressed:bg-blue-200 aria-pressed:text-blue-950 aria-pressed:font-semibold"
            :class="{
              'text-slate-400': day.date.getMonth() !== cursor.getMonth(),
              'bg-blue-50 text-blue-800':
                !error && start && end && day.iso > start && day.iso < end,
              'font-bold underline underline-offset-4': day.iso === today,
            }"
            :data-date="day.iso"
            :disabled="day.date.getFullYear() < 1 || day.date.getFullYear() > 9999"
            :aria-label="day.date.toLocaleDateString(locale, { dateStyle: 'full' })"
            :aria-pressed="day.iso === start || day.iso === end"
            :tabindex="day.iso === localDay(cursor) ? 0 : -1"
            @keydown="move($event, day.date)"
            @click="select(day.iso)"
          >
            {{ day.date.getDate() }}
          </button>
        </div>
        <div class="flex justify-end gap-2 pt-1">
          <Button variant="neutral" @click="dialog?.close()">{{ t('creation.cancel') }}</Button>
          <Button variant="primary" type="submit" :disabled="!!error">{{
            t('listing.applyDates')
          }}</Button>
        </div>
      </form>
    </dialog>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { CalendarDays, ChevronLeft, ChevronRight } from '@lucide/vue'
import { Button } from '@packages/ui'
import { activityDateRange, calendarDays, localDay, validActivityDate } from '@/utils/activityDates'

const props = defineProps<{ from: string; until: string }>()
const emit = defineEmits<{
  apply: [value: { from: string | undefined; until: string | undefined }]
}>()
const { t, locale } = useI18n()
const dialog = ref<HTMLDialogElement>()
const editing = ref(false)
const start = ref('')
const end = ref('')
const today = ref('')
const startInvalid = computed(() => !!start.value && !validActivityDate(start.value))
const endInvalid = computed(() => !!end.value && !validActivityDate(end.value))
const reversed = computed(() => !startInvalid.value && !!end.value && end.value < start.value)
const error = computed(() => {
  if (startInvalid.value || endInvalid.value)
    return t('listing.invalidDate', { example: today.value })
  return reversed.value ? t('listing.reversedDates') : ''
})
const cursor = ref(new Date())
const summary = computed(() => [props.from || '…', props.until || '…'].join(' – '))
const label = computed(() =>
  [t('listing.dates'), props.from || props.until ? summary.value : ''].join(' ').trim()
)
const parse = (iso: string) => new Date(iso + 'T12:00:00')
const presets = computed(() =>
  [0, 7, 30, 365].map((days) => ({ days, ...activityDateRange(days, parse(today.value)) }))
)
const days = computed(() =>
  calendarDays(cursor.value, locale.value === 'en' || locale.value === 'ja' ? 0 : 1).map(
    (date) => ({ date, iso: localDay(date) })
  )
)
watch(
  () => [props.from, props.until],
  () => dialog.value?.close()
)

async function open() {
  today.value = localDay(new Date())
  start.value = props.from
  end.value = props.until
  syncMonth(start.value || end.value || today.value)
  editing.value = true
  await nextTick()
  dialog.value?.showModal()
}
function commit(from: string, until: string) {
  dialog.value?.close()
  emit('apply', { from: from || undefined, until: until || undefined })
}
function syncMonth(iso: string) {
  if (validActivityDate(iso)) cursor.value = parse(iso)
}
function select(iso: string) {
  if (!validActivityDate(start.value) || end.value) {
    start.value = iso
    end.value = ''
  } else {
    end.value = iso < start.value ? start.value : iso
    if (iso < start.value) start.value = iso
  }
  syncMonth(iso)
}
function step(delta: number) {
  const next = new Date(cursor.value)
  next.setMonth(next.getMonth() + delta, 1)
  syncMonth(localDay(next))
}
async function move(event: KeyboardEvent, date: Date) {
  const delta = new Map([
    ['ArrowLeft', -1],
    ['ArrowRight', 1],
    ['ArrowUp', -7],
    ['ArrowDown', 7],
  ]).get(event.key)
  if (!delta) return
  event.preventDefault()
  const next = new Date(date)
  next.setDate(next.getDate() + delta)
  syncMonth(localDay(next))
  await nextTick()
  dialog.value?.querySelector<HTMLButtonElement>('[tabindex="0"]')?.focus()
}
</script>
