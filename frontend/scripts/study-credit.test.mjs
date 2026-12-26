import assert from 'node:assert/strict'
import test from 'node:test'
import { useStudyCredit } from '../src/composables/useStudyCredit.ts'

test('a resumed queue keeps its completion count without awarding old answers again', () => {
  const lesson = useStudyCredit()
  lesson.restore(4)
  assert.equal(lesson.answered.value, 4)
  assert.equal(lesson.committed.value, 0)
  lesson.record()
  assert.equal(lesson.answered.value, 5)
  assert.equal(lesson.committed.value, 1)
  assert.equal(useStudyCredit().answered.value, 0)
})

test('a rejected review leaves credit unchanged and a successful retry counts once', async () => {
  const lesson = useStudyCredit()
  await assert.rejects(
    lesson.save(async () => {
      throw new Error('offline')
    })
  )
  assert.equal(lesson.answered.value, 0)
  await lesson.save(async () => {})
  assert.equal(lesson.answered.value, 1)
  assert.equal(lesson.committed.value, 1)
})
