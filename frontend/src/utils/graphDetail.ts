type Point = { id: string; x: number; y: number; width: number }
type Level = Point & { dotAt: number; labelAt: number }

export function frameGraph(points: Point[], width: number, height: number) {
  const ys = points.map((p) => p.y)
  const top = points.length ? Math.min(...ys) : 0
  const dy = points.length ? Math.max(...ys) - top : 0
  // Only the two extreme labels need edge clearance. A long word near
  // the centre should not leave large empty gutters on a phone.
  let horizontal = 1
  for (const a of points)
    for (const b of points) {
      if (b.x > a.x)
        horizontal = Math.min(
          horizontal,
          Math.max(1, width - 12 - (a.width + b.width) / 2) / (b.x - a.x)
        )
    }
  const zoom = Math.min(1, horizontal, Math.max(1, height - 48) / Math.max(1, dy))
  const min = points.length ? Math.min(...points.map((p) => p.x * zoom - p.width / 2)) : 0
  const max = points.length ? Math.max(...points.map((p) => p.x * zoom + p.width / 2)) : 0
  return {
    zoom,
    pan: { x: (width - min - max) / 2, y: height / 2 - (top + dy / 2) * zoom },
  }
}

// Each event either adds a dot or promotes a dot to a word. Once placed, a
// rectangle only grows. Later events must clear it on at least one axis.
// This gives nested levels at any zoom, independent of pan and gesture history.
// O(n²) once per layout, then just two threshold checks per node on zoom.
export function graphLevels(points: Point[], anchor: string | null): Level[] {
  const levels = points.map((p) => ({ ...p, dotAt: Infinity, labelAt: Infinity }))
  if (!levels.length) return []
  const cx = points.reduce((s, p) => s + p.x, 0) / points.length
  const cy = points.reduce((s, p) => s + p.y, 0) / points.length
  const distance = (p: Point) => Math.hypot(p.x - cx, p.y - cy)
  const first =
    levels.find((p) => p.id === anchor) ??
    levels.reduce((a, b) => (distance(a) <= distance(b) ? a : b))
  const pending = levels.flatMap((node) =>
    [true, false].map((label) => ({
      node,
      label,
      at: 0,
      width: label ? node.width : 14,
      height: label ? 30 : 14,
    }))
  )
  let next = pending.find((e) => e.node === first && e.label)
  while (next && Number.isFinite(next.at)) {
    const placed = next
    const { node, at, label } = placed
    node.dotAt = Math.min(node.dotAt, at)
    if (label) node.labelAt = at
    next = undefined
    for (const e of pending) {
      if (e.node.labelAt !== Infinity || (!e.label && e.node.dotAt !== Infinity)) continue
      if (e.node !== node) {
        const gap = e.label || label ? 8 : 13
        const zx = ((e.width + placed.width) / 2 + gap) / Math.abs(node.x - e.node.x)
        const zy = ((e.height + placed.height) / 2 + gap) / Math.abs(node.y - e.node.y)
        e.at = Math.max(e.at, Math.min(zx, zy))
      }
      if (!next || e.at < next.at) next = e
    }
  }
  return levels
}

// A maximum spanning forest keeps each region connected while intermediate
// points are suppressed. Reveal the remaining links with both endpoints.
export function edgeLevels(
  nodes: Pick<Level, 'id' | 'dotAt'>[],
  links: { source: string; target: string; similarity: number }[]
) {
  const scales = new Map(nodes.map((n) => [n.id, n.dotAt]))
  const component = new Map(nodes.map((n) => [n.id, n.id]))
  const root = (id: string) => {
    let parent = component.get(id)
    while (parent !== undefined && parent !== id) {
      id = parent
      parent = component.get(id)
    }
    return id
  }
  const result = links.map((e) =>
    Math.max(scales.get(e.source) ?? Infinity, scales.get(e.target) ?? Infinity)
  )
  const order = links
    .map((link, index) => ({ link, index }))
    .sort((a, b) => b.link.similarity - a.link.similarity)
  for (const { link, index } of order) {
    const from = root(link.source),
      to = root(link.target)
    if (from === to || !component.has(from) || !component.has(to)) continue
    component.set(from, to)
    result[index] = 0
  }
  return result
}
