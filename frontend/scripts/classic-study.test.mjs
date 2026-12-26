import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const page = readFileSync(new URL('../src/pages/FlashcardStudyView.vue', import.meta.url), 'utf8')

test('the last quiz and typed answers use the same save action as earlier cards', () => {
  const controls = page.slice(
    page.indexOf('class="study-controls-dock"'),
    page.indexOf('<ModalComponent')
  )
  assert.ok(!controls.includes('router.back()'))
  assert.ok(controls.includes('@click="advanceGradedCard()"'))
  assert.ok(controls.includes('v-else-if="quizResult || fillinResult"'))
})

test('the classic study queue keeps a displayed last card and respects single-card sessions', () => {
  const refill = page.slice(
    page.indexOf('async function checkForDueChanges()'),
    page.indexOf('// --- Focus')
  )
  assert.ok(
    refill.replace(/\s+/g, ' ').includes('currentCard.value || remainingCards.value.length')
  )
  assert.ok(refill.includes('singleCardSession.value'))
})

test('keyboard shortcuts do not call DOM methods on UI component instances', () => {
  assert.doesNotMatch(page, /ButtonRef\.value\??\.(?:focus|click)\(/)
})
