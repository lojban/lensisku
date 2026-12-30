import test from 'node:test'
import assert from 'node:assert/strict'
import {
  activityDateRange,
  calendarDays,
  localDay,
  validActivityDate,
} from '../src/utils/activityDates.ts'

test('activity ranges include today and use local calendar days', () => {
  const today = new Date(2024, 2, 1, 0, 15)
  assert.deepEqual(activityDateRange(7, today), { from: '2024-02-24', until: '2024-03-01' })
  assert.deepEqual(activityDateRange(365, today), { from: '2023-03-03', until: '2024-03-01' })
  assert.deepEqual(activityDateRange(0, today), { from: '', until: '' })
  assert.deepEqual(activityDateRange(30, new Date(2024, 2, 31, 0, 15)), {
    from: '2024-03-02',
    until: '2024-03-31',
  })
})

test('calendar stays six weeks tall across leap days and year boundaries', () => {
  const days = calendarDays(new Date(2024, 1, 29), 1).map(localDay)
  assert.equal(days.length, 42)
  assert.equal(days[0], '2024-01-29')
  assert.equal(days[31], '2024-02-29')
  assert.equal(localDay(calendarDays(new Date(2025, 0, 1), 0)[0]), '2024-12-29')
})

test('typed and URL dates must be real calendar days with four-digit years', () => {
  for (const iso of ['0001-01-01', '2024-02-29', '9999-12-31']) {
    assert.equal(validActivityDate(iso), iso)
  }
  for (const iso of ['', '0000-01-01', '2025-02-29', '2024-04-31', '2024-2-1', '2024-13-01']) {
    assert.equal(validActivityDate(iso), '')
  }
})
