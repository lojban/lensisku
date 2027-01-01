import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const read = (file) => readFileSync(new URL('../src/' + file + '.vue', import.meta.url), 'utf8')
const view = read('pages/FlashcardCollectionView')
const list = read('components/levels/CourseOrderedList')

test('the first collection request reserves the card list space', () => {
  assert.ok(view.includes('<PageSkeleton v-if="!collection && isLoading"'))
})

test('flat and grouped flashcards eagerly render only the first screen of text', () => {
  assert.equal(list.match(/<slot name="item"[^>]+:eager="index < 5"/g)?.length, 2)
  assert.ok(view.includes('#item="{ item: card, eager }"'))
  const previews = view.match(/<DefinitionContent\b[^>]*\/>/g) ?? []
  assert.equal(previews.length, 3)
  for (const preview of previews) assert.match(preview, /:eager="eager"/)
  for (const field of ['free_content_front', 'free_content_back', 'notes']) {
    assert.ok(previews.some((preview) => preview.includes('card.flashcard.' + field)))
  }
})
