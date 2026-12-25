import { expect, test } from 'vitest'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { CellStyle } from '@/lib/bindings/CellStyle'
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
  expect(fileColumnWidths(lookOf([10, null, null], 20), ESTIMATE)).toEqual([76, 152, 152])
})

test('file_widths_null_falls_to_the_next_step', () => {
  expect(fileColumnWidths(lookOf([null, 10, null]), ESTIMATE)).toEqual([100, 76, 300])
})

test('file_widths_shorter_than_the_columns_uses_default_then_estimate', () => {
  expect(fileColumnWidths(lookOf([10]), ESTIMATE)).toEqual([76, 200, 300])
  expect(fileColumnWidths(lookOf([10], 5), ESTIMATE)).toEqual([76, 38, 38])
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
  expect(fileColumnWidths(lookOf(widths, 10), [1, 2, 3, 4])).toEqual([76, 76, 76, 76])
  expect(fileColumnWidths(lookOf(widths), [1, 2, 3, 4])).toEqual([1, 2, 3, 4])
})

test('file_widths_double_at_200_percent_in_the_shared_geometry', () => {
  const widths = fileColumnWidths(lookOf([10, 20]), [100, 100])
  expect(columnGeometry(widths, 2, 200).widths).toEqual([152, 304])
})

const textRow = (text: string): TableCell[] => [{ kind: 'Text', truncated: false, text }]
// A fake font: capitals are twice as wide, and bold is wider still.
const measure = (text: string, bold: boolean) => [...text].reduce((sum, char) => sum + (char === char.toUpperCase() ? 20 : 10), 0) * (bold ? 1.5 : 1)

test('the column fits its widest text, not the one with more characters', () => {
  const rows = [textRow('abcdefgh'), textRow('ABCDEF')]

  expect(columnWidths(['n'], rows, measure)).toEqual([140])
})

test('the header name is measured in bold', () => {
  expect(columnWidths(['ABCDEF'], [textRow('ABCDEF')], measure)).toEqual([200])
})

const style: CellStyle = { bold: false, italic: false, size: null, align: null, checkbox: false }

test('a bold cell is measured in bold', () => {
  const rows: TableCell[][] = [[{ kind: 'Text', truncated: false, text: 'ABCDEF', style: 0 }]]

  expect(columnWidths(['n'], rows, measure, { styles: [{ ...style, bold: true }] })).toEqual([200])
})

// The same fake font, proportional to the size of the text.
const sized = (text: string, bold: boolean, size = 12) => (measure(text, bold) * size) / 12

test('a cell with a larger font gets a wider column', () => {
  const rows: TableCell[][] = [[{ kind: 'Text', truncated: false, text: 'ABCDEF', style: 0 }]]

  expect(columnWidths(['n'], rows, sized, { styles: [{ ...style, size: 1.5 }] })).toEqual([200])
})

test('a boolean is measured as the word it shows', () => {
  const rows: TableCell[][] = [[{ kind: 'Boolean', truncated: false, text: 'true' }]]
  const booleans = { true: 'VERDADEIRO', false: 'FALSO' }

  expect(columnWidths(['n'], rows, measure, { booleans })).toEqual([220])
})

test('a styled header cell is measured as it shows', () => {
  const header = [{ kind: 'Boolean' as const, truncated: false, style: 0 }]
  const shown = { header, styles: [{ ...style, size: 1.5 }], booleans: { true: 'VERDADEIRO', false: 'FALSO' } }

  expect(columnWidths(['false'], [], sized, shown)).toEqual([170])
})

test('a column with a file width is not measured', () => {
  const measured: string[] = []
  const spy = (text: string) => measured.push(text)

  columnWidths(['a', 'b'], [[...textRow('first'), ...textRow('second')]], spy, {}, lookOf([13]))

  expect(measured).toEqual(['b', 'second'])
})

test('a header cell with an unknown style is measured in bold', () => {
  const header = [{ kind: 'Text' as const, truncated: false, style: 9 }]

  expect(columnWidths(['ABCDEF'], [], measure, { header, styles: [style] })).toEqual([200])
})

test('a file width holds as many digits as it did in the monospaced font', () => {
  // A cell takes 21px of padding and border; a digit of Cantarell 12px is 7.62px wide.
  const digits = (width: number) => Math.floor((width - 21) / 7.62)

  expect(fileColumnWidths(lookOf([10, 13, 20]), [0, 0, 0]).map(digits)).toEqual([7, 10, 17])
})
