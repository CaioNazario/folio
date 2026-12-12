import { expect, test } from 'vitest'
import type { TableCell } from '@/lib/bindings/TableCell'
import { columnWidths } from './tableLayout'

test('column_widths_sample_is_bounded_for_wide_sheets', () => {
  let reads = 0
  const counted = (): TableCell => ({
    kind: 'Text',
    truncated: false,
    get text() {
      reads += 1
      return 'x'
    },
  })
  const names = Array.from({ length: 16_384 }, (_, column) => `c${column}`)
  const row = names.map(counted)
  const rows = Array.from({ length: 200 }, () => row)

  const widths = columnWidths(names, rows)

  expect(widths).toHaveLength(16_384)
  expect(reads).toBeLessThanOrEqual(100_000)
})

test('column widths still follow the first 200 rows of a narrow table', () => {
  const row = (text: string): TableCell[] => [{ kind: 'Text', truncated: false, text }]
  const rows = [...Array.from({ length: 200 }, () => row('a')), row('a very long text that is never sampled')]

  expect(columnWidths(['n'], rows)).toEqual([64])
})
