import type { Range } from './tableLayout'

/** Columns kept in the DOM beyond each edge of the viewport. */
export const OVERSCAN = 3

// Where each column starts, and where the last one ends: `widths.length + 1`
// entries, so the width of a column is the difference of two neighbors.
export function columnOffsets(widths: number[]): number[] {
  const offsets = [0]
  for (const width of widths) offsets.push(offsets[offsets.length - 1] + width)
  return offsets
}

// The column that holds the pixel `x`, by binary search; the first or last
// column when `x` is outside the sheet.
function columnAt(offsets: number[], x: number): number {
  let low = 0
  let high = offsets.length - 2
  while (low < high) {
    const mid = (low + high + 1) >> 1
    if (offsets[mid] <= x) low = mid
    else high = mid - 1
  }
  return low
}

// The columns to keep in the DOM: the ones under the viewport (`left` and
// `width` in the coordinates of `offsets`) plus the overscan. `last` is exclusive.
export function visibleColumns(offsets: number[], left: number, width: number, overscan = OVERSCAN): Range {
  const count = offsets.length - 1
  if (count <= 0) return { first: 0, last: 0 }
  const first = columnAt(offsets, left)
  const last = columnAt(offsets, Math.max(left, left + width - 1))
  return {
    first: Math.max(0, first - overscan),
    last: Math.min(count, last + 1 + overscan),
  }
}
