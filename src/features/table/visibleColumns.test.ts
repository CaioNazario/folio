import { expect, test } from 'vitest'
import { columnOffsets, visibleColumns } from './visibleColumns'

const WIDE = columnOffsets(Array.from({ length: 16_384 }, () => 100))

test('visible_columns_are_the_range_under_the_viewport_plus_overscan', () => {
  // The viewport 5000..6000 covers columns 50 to 59; three more on each side.
  expect(visibleColumns(WIDE, 5000, 1000)).toEqual({ first: 47, last: 63 })
})

test('visible columns stop at the edges of the sheet', () => {
  expect(visibleColumns(WIDE, 0, 1000)).toEqual({ first: 0, last: 13 })
  expect(visibleColumns(WIDE, 16_384 * 100, 1000)).toEqual({
    first: 16_380,
    last: 16_384,
  })
})

test('visible columns follow uneven widths', () => {
  const offsets = columnOffsets([50, 200, 30, 400, 80, 80, 80, 80])
  expect(visibleColumns(offsets, 260, 100, 0)).toEqual({ first: 2, last: 4 })
  expect(visibleColumns(offsets, 260, 450, 0)).toEqual({ first: 2, last: 5 })
})

test('a sheet without columns has no visible range', () => {
  expect(visibleColumns(columnOffsets([]), 0, 600)).toEqual({
    first: 0,
    last: 0,
  })
})
