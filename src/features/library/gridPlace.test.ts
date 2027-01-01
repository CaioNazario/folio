import { expect, test } from 'vitest'
import { gridMetrics } from './gridMetrics'
import { NEW_PLACE, place, scrolled } from './gridPlace'

// The area scrolls and the grid starts `start` pixels into what it holds.
function screen(start: number, scrollTop: number) {
  const area = { scrollTop, getBoundingClientRect: () => ({ top: 0 }) } as unknown as HTMLElement
  const grid = { offsetTop: start, getBoundingClientRect: () => ({ top: start - area.scrollTop }) } as unknown as HTMLElement
  return { area, grid }
}

test('a section that appears above the grid keeps the first visible document', () => {
  const metrics = gridMetrics(1042, 500)
  const without = screen(100, 0)
  const placed = place(without.area, without.grid, NEW_PLACE, metrics, true)
  without.area.scrollTop = 100 + metrics.pitch
  const kept = scrolled(without.area, without.grid, placed, metrics)

  const below = screen(300, kept.top)
  place(below.area, below.grid, kept, metrics, false)

  expect(below.area.scrollTop).toBe(300 + metrics.pitch)
})
