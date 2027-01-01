import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const page = readFileSync(new URL('../src/pages/FlashcardStudyView.vue', import.meta.url), 'utf8')

test('the last quiz and typed answers use the same save action as earlier cards', () => {
  const controls = page.slice(
    page.indexOf('class="study-card-panel '),
    page.indexOf('class="study-controls-dock"')
  )
  assert.ok(!controls.includes('router.back()'))
  assert.ok(controls.includes('@click="advanceGradedCard()"'))
  assert.ok(controls.includes('v-if="showInlineAction"'))
  assert.ok(controls.includes('@click="submitAnswer(4)"'))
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

test('correct and incorrect results both wait for manual advance', () => {
  const dock = page.slice(
    page.lastIndexOf('<div', page.indexOf('class="study-controls-dock"')),
    page.indexOf('<ModalComponent')
  )
  assert.ok(dock.includes('v-if="!showInlineAction &&'))
  assert.doesNotMatch(dock, /nextCardButtonRef|gradeCorrect|isFillinCorrect/)
  assert.match(
    page,
    /else if \(pendingGradeCommit\.value\) nextCardButtonRef\.value\?\.\$el\.focus\(\)/
  )
  assert.doesNotMatch(page, /useStudyAutoAdvance|setTimeout/)
})
