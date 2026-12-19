import { expect, test } from 'vitest'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { SheetLook } from '@/lib/bindings/SheetLook'
import { columnGeometry, columnWidths, fileColumnWidths } from './tableLayout'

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

const lookOf = (widths: Array<number | null>, defaultWidth: number | null = null): SheetLook => ({ styles: [], widths, defaultWidth, headerRows: [] })
const ESTIMATE = [100, 200, 300]

test('file_widths_explicit_beats_sheet_default_and_default_beats_estimate', () => {
  expect(fileColumnWidths(lookOf([10, null, null], 20), ESTIMATE)).toEqual([72, 144, 144])
})

test('file_widths_null_falls_to_the_next_step', () => {
  expect(fileColumnWidths(lookOf([null, 10, null]), ESTIMATE)).toEqual([100, 72, 300])
})

test('file_widths_shorter_than_the_columns_uses_default_then_estimate', () => {
  expect(fileColumnWidths(lookOf([10]), ESTIMATE)).toEqual([72, 200, 300])
  expect(fileColumnWidths(lookOf([10], 5), ESTIMATE)).toEqual([72, 36, 36])
})

test('file_widths_without_sheet_look_keep_the_estimate', () => {
  expect(fileColumnWidths(null, ESTIMATE)).toEqual(ESTIMATE)
  expect(fileColumnWidths(undefined, ESTIMATE)).toEqual(ESTIMATE)
})

test('file_widths_are_clamped_between_32_and_640_pixels', () => {
  expect(fileColumnWidths(lookOf([1, 1000]), [100, 100])).toEqual([32, 640])
})

test('file_widths_invalid_values_fall_to_the_next_step', () => {
  const widths = [0, -3, Number.NaN, Number.POSITIVE_INFINITY]
  expect(fileColumnWidths(lookOf(widths, 10), [1, 2, 3, 4])).toEqual([72, 72, 72, 72])
  expect(fileColumnWidths(lookOf(widths), [1, 2, 3, 4])).toEqual([1, 2, 3, 4])
})

test('file_widths_double_at_200_percent_in_the_shared_geometry', () => {
  const widths = fileColumnWidths(lookOf([10, 20]), [100, 100])
  expect(columnGeometry(widths, 2, 200).widths).toEqual([144, 288])
})
