import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import test from 'node:test'
import { imageAccept, validateImageFile } from '../src/utils/imageUpload.ts'

const bytes = await readFile(new URL('../public/lingo/bla1.webp', import.meta.url))

for (const target of ['image', 'profile', 'cover']) {
  test(`${target} accepts WebP with or without a browser MIME type`, async () => {
    assert.ok(imageAccept(target).split(',').includes('image/webp'))
    for (const type of ['image/webp', '', 'application/octet-stream']) {
      const file = await validateImageFile(new File([bytes], 'image.webp', { type }), target)
      assert.equal(file.type, 'image/webp')
      assert.deepEqual(Buffer.from(await file.arrayBuffer()), bytes)
    }
  })
}

test('rejects mislabeled WebP and oversized files', async () => {
  const fake = new File(['<svg/>'], 'fake.webp', { type: 'image/webp' })
  assert.equal(await validateImageFile(fake, 'image'), 'profile.uploadError.invalidType')
  const large = new File([bytes, new Uint8Array(5 * 1024 * 1024)], 'large.webp')
  assert.equal(await validateImageFile(large, 'image'), 'profile.uploadError.tooLarge')
})

test('GIF and SVG stay limited to their respective upload targets', async () => {
  const gif = new File(['GIF89a'], 'example.gif', { type: 'image/gif' })
  const svg = new File(['<svg/>'], 'example.svg', { type: 'image/svg+xml' })
  assert.equal(await validateImageFile(gif, 'image'), gif)
  assert.equal(await validateImageFile(svg, 'cover'), svg)
  for (const [file, target] of [
    [gif, 'cover'],
    [svg, 'image'],
    [gif, 'profile'],
    [svg, 'profile'],
  ]) {
    assert.equal(await validateImageFile(file, target), 'profile.uploadError.invalidType')
  }
})
