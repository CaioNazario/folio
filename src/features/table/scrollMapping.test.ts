import { describe, expect, test } from 'vitest'
import { MAX_SPACER_HEIGHT, isScaled, rowAtScroll, scrollForRow, spacerHeight, visibleRows } from './scrollMapping'

const geometry = (total: number, rowHeight = 28, viewportHeight = 600) => ({ total, rowHeight, viewportHeight })
const HUGE = geometry(50_000_000)

describe('below the cap', () => {
  test('keeps real pixels', () => {
    const small = geometry(1000)
    expect(isScaled(small)).toBe(false)
    expect(spacerHeight(small)).toBe(1001 * 28)
    expect(rowAtScroll(28 * 500 + 5, small)).toBe(500)
    expect(scrollForRow(500, small)).toBe(28 * 500)
  })

  test('stays real at the largest table that fits the cap', () => {
    const edge = geometry(Math.floor(MAX_SPACER_HEIGHT / 28) - 1)
    expect(isScaled(edge)).toBe(false)
    expect(isScaled(geometry(edge.total + 1))).toBe(true)
  })
})

describe('above the cap', () => {
  test('caps the spacer', () => {
    expect(isScaled(HUGE)).toBe(true)
    expect(spacerHeight(HUGE)).toBe(MAX_SPACER_HEIGHT)
  })

  test('starts at the first row', () => {
    expect(rowAtScroll(0, HUGE)).toBe(0)
    expect(scrollForRow(0, HUGE)).toBe(0)
  })

  test('reaches the last row at the end of the scrollbar', () => {
    const end = MAX_SPACER_HEIGHT - 600
    expect(rowAtScroll(end, HUGE)).toBe(HUGE.total - visibleRows(HUGE))
    expect(rowAtScroll(end - 1, HUGE)).toBe(HUGE.total - visibleRows(HUGE))
    expect(scrollForRow(HUGE.total, HUGE)).toBe(end)
  })

  test('maps the middle of the scrollbar to the middle of the rows', () => {
    const middle = rowAtScroll((MAX_SPACER_HEIGHT - 600) / 2, HUGE)
    expect(middle).toBeGreaterThan(24_999_000)
    expect(middle).toBeLessThan(25_001_000)
  })

  test('resumes at a saved row within the pixels one scroll step covers', () => {
    const saved = 31_234_567
    const back = rowAtScroll(scrollForRow(saved, HUGE), HUGE)
    expect(Math.abs(back - saved)).toBeLessThanOrEqual(Math.ceil(HUGE.total / (MAX_SPACER_HEIGHT - 600)))
  })

  test('never goes past the last row nor before the first', () => {
    expect(rowAtScroll(-50, HUGE)).toBe(0)
    expect(rowAtScroll(MAX_SPACER_HEIGHT * 2, HUGE)).toBe(HUGE.total - visibleRows(HUGE))
  })

  test('follows the row height of the zoom and of the drawer layout', () => {
    const drawer = geometry(50_000_000, 44)
    expect(spacerHeight(drawer)).toBe(MAX_SPACER_HEIGHT)
    expect(rowAtScroll(MAX_SPACER_HEIGHT - 600, drawer)).toBe(drawer.total - visibleRows(drawer))
  })

  test('a growing total keeps the scroll range and moves the rows', () => {
    const grown = geometry(60_000_000)
    expect(spacerHeight(grown)).toBe(spacerHeight(HUGE))
    expect(rowAtScroll(7_000_000, grown)).toBeGreaterThan(rowAtScroll(7_000_000, HUGE))
  })
})
