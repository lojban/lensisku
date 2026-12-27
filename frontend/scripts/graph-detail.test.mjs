import test from 'node:test'
import assert from 'node:assert/strict'
import { graphLevels, frameGraph, edgeLevels } from '../src/utils/graphDetail.ts'

const points = Array.from({ length: 200 }, (_, i) => ({
  id: String(i),
  x: (i % 20) * 43,
  y: Math.floor(i / 20) * 39,
  width: 50 + (i % 6) * 12,
}))
test('zoom reveals intermediate points, preserving every earlier label and position', () => {
  const original = structuredClone(points)
  const levels = graphLevels(points, '83')
  const anchor = levels.find((n) => n.id === '83')
  assert.equal(anchor.labelAt, 0)
  let prev = 0
  for (const zoom of [0.2, 0.5, 1, 2, 4, 8]) {
    const visible = levels.filter((n) => n.dotAt <= zoom)
    assert.ok(visible.length >= prev)
    if (zoom === 0.2) assert.ok(visible.length > 4 && visible.length < 100)
    prev = visible.length
    for (const [i, n] of visible.entries()) {
      assert.ok(n.labelAt >= n.dotAt)
      for (const m of visible.slice(i + 1)) {
        const width = (p) => (p.labelAt <= zoom ? p.width : 14)
        const height = (p) => (p.labelAt <= zoom ? 30 : 14)
        assert.ok(
          Math.abs(n.x - m.x) * zoom >= (width(n) + width(m)) / 2 ||
            Math.abs(n.y - m.y) * zoom >= (height(n) + height(m)) / 2
        )
      }
    }
  }
  assert.equal(prev, points.length)
  assert.ok(levels.every((n) => n.labelAt <= 8))
  assert.deepEqual(graphLevels(points, '83'), levels)
  assert.deepEqual(points, original)
})
test('framing includes all extremes and handles empty, overlapping and singleton graphs', () => {
  assert.deepEqual(graphLevels([], null), [])
  const p = points[0]
  const overlap = graphLevels([p, { ...p, id: 'other' }], null)
  assert.equal(overlap.filter((n) => n.dotAt <= 100).length, 1)
  for (const nodes of [[], [p], points]) {
    const { zoom, pan } = frameGraph(nodes, 298, 350)
    assert.ok(zoom > 0 && Number.isFinite(zoom))
    for (const n of nodes) {
      const x = n.x * zoom + pan.x,
        y = n.y * zoom + pan.y
      assert.ok(x >= n.width / 2 && x <= 298 - n.width / 2 && y >= 15 && y <= 335)
    }
  }
})

test('the overview retains the strongest connected paths without making up links', () => {
  const levels = [
    { id: 'a', dotAt: 0 },
    { id: 'b', dotAt: 1 },
    { id: 'c', dotAt: 3 },
    { id: 'd', dotAt: 2 },
    { id: 'e', dotAt: 5 },
  ]
  const links = [
    { source: 'a', target: 'c', similarity: 0.4 },
    { source: 'b', target: 'c', similarity: 0.8 },
    { source: 'a', target: 'b', similarity: 0.9 },
    { source: 'd', target: 'e', similarity: 0.3 },
  ]
  assert.deepEqual(edgeLevels(levels, links), [3, 0, 0, 0])
})
