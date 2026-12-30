export function validActivityDate(value: string) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value) || value.startsWith('0000')) return ''
  const date = new Date(value)
  // JavaScript normalizes dates such as February 30 into the following month.
  return Number.isFinite(date.getTime()) && date.toISOString().startsWith(value) ? value : ''
}

export function localDay(date: Date) {
  return [date.getFullYear(), date.getMonth() + 1, date.getDate()]
    .map((part, i) => String(part).padStart(i ? 2 : 4, '0'))
    .join('-')
}

// Match the listing's local-midnight boundaries, including across daylight saving changes.
export function activityDateRange(days: number, today = new Date()) {
  if (!days) return { from: '', until: '' }
  const date = new Date(today)
  date.setDate(date.getDate() - days + 1)
  return { from: localDay(date), until: localDay(today) }
}

export function calendarDays(month: Date, firstDay: number) {
  const first = new Date(month)
  first.setDate(1)
  const offset = (first.getDay() - firstDay + 7) % 7
  return Array.from({ length: 42 }, (_, i) => {
    const day = new Date(first)
    day.setDate(1 + i - offset)
    return day
  })
}
