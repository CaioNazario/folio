import { act, fireEvent, screen, within } from '@testing-library/react'
import { createRef } from 'react'
import i18n from 'i18next'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { mockCommands, renderWithProviders } from '@/test-utils'
import { RowStore } from './RowStore'
import { TableGrid } from './TableGrid'

// Columns are virtual too: only those near the viewport exist in the DOM.

const COLUMNS = 2000
const WIDTH = 64
const VIEWPORT = 600
const names = Array.from({ length: COLUMNS }, (_, column) => `c${column}`)
const cell = (text: string): TableCell => ({
  kind: 'Text',
  truncated: false,
  text,
})
const rowOf = (index: number) => names.map((_, column) => cell(`r${index}c${column}`))

function setup(sheetLook: TableInfo['sheetLook'] = null, body: TableCell[][] = [rowOf(0), rowOf(1)]) {
  const rows = {
    rows: body,
    counted: body.length,
    complete: true,
    failedAfterRow: null,
  }
  const info: TableInfo = {
    encoding: 'Utf8',
    separator: 'Comma',
    hasHeader: true,
    headerGuessed: false,
    columns: names,
    rows,
    position: null,
    sheets: null,
    sheet: null,
    sheetTooLarge: null,
    sheetLook,
  }
  const scroller = createRef<HTMLElement>()
  const store = new RowStore('d', rows)
  renderWithProviders(<TableGrid store={store} info={info} startRow={0} zoom={100} onZoom={() => {}} onTop={() => {}} scroller={scroller} />)
  return screen.getByRole('table')
}

const scrollTo = (table: HTMLElement, scrollLeft: number) => fireEvent.scroll(table, { target: { scrollLeft } })
const firstRow = () => screen.getAllByRole('row')[1]
const headerRow = () => screen.getAllByRole('row')[0]
const titlesOf = (row: HTMLElement) =>
  within(row)
    .queryAllByRole('columnheader').slice(1)
    .map((header) => header.getAttribute('title'))
const columnsOf = (row: HTMLElement) =>
  within(row)
    .queryAllByRole('cell')
    .map((node) => Number(/c(\d+)$/.exec(node.textContent ?? '')?.[1]))
const leftSpacer = (row: HTMLElement) => Number.parseFloat((row.children[1] as HTMLElement).style.width)

beforeEach(() => {
  mockCommands({})
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(VIEWPORT)
})
afterEach(() => {
  vi.restoreAllMocks()
  return i18n.changeLanguage('pt-BR')
})

test('only_visible_columns_exist_in_the_dom_for_header_and_rows', () => {
  setup()

  expect(within(headerRow()).getAllByRole('columnheader').length).toBeLessThan(40)
  expect(within(firstRow()).getAllByRole('cell').length).toBeLessThan(40)
  expect(screen.queryByText('r0c1999')).not.toBeInTheDocument()
})

test('horizontal_scroll_moves_the_rendered_column_window_keeping_header_aligned', () => {
  const table = setup()

  scrollTo(table, 64 * 1000)

  const cells = columnsOf(firstRow())
  expect(cells[0]).toBeGreaterThan(900)
  expect(cells).toContain(1000)
  expect(screen.queryByText('r0c0')).not.toBeInTheDocument()
  expect(titlesOf(headerRow())).toEqual(cells.map((column) => `c${column}`))
  expect(leftSpacer(headerRow())).toBe(leftSpacer(firstRow()))
  expect(leftSpacer(firstRow())).toBe(cells[0] * WIDTH)
})

test('resizing_a_column_shifts_the_following_offsets', () => {
  const table = setup()
  const border = within(headerRow()).getAllByRole('columnheader')[1].lastElementChild as HTMLElement

  fireEvent.pointerDown(border, { clientX: 100 })
  fireEvent.pointerMove(window, { clientX: 136 })
  fireEvent.pointerUp(window)
  scrollTo(table, 64 * 1000)

  const first = columnsOf(firstRow())[0]
  expect(leftSpacer(firstRow())).toBe(36 + first * WIDTH)
  expect(leftSpacer(headerRow())).toBe(36 + first * WIDTH)
})

test('row_number_column_stays_fixed_while_columns_scroll', () => {
  const table = setup()

  scrollTo(table, 64 * 1000)

  const number = within(firstRow()).getByRole('rowheader')
  expect(number).toHaveTextContent('1')
  expect(number).toHaveClass('sticky', 'left-0')
  expect(within(headerRow()).getAllByRole('columnheader')[0]).toHaveClass('sticky', 'left-0')
})

const fileLook = (widths: Array<number | null>): NonNullable<TableInfo['sheetLook']> => ({ styles: [], widths, defaultWidth: null, headerRows: [] })
const widthOf = (node: HTMLElement) => Number.parseFloat(node.style.width)
const wide = fileLook(names.map(() => 10))

test('columns_open_with_the_width_of_the_file_in_header_and_body', () => {
  setup(fileLook([10, 20]))

  expect(within(headerRow()).getAllByRole('columnheader').slice(1, 3).map(widthOf)).toEqual([76, 152])
  expect(within(firstRow()).getAllByRole('cell').slice(0, 2).map(widthOf)).toEqual([76, 152])
})

test('dragging_a_border_beats_the_width_of_the_file', () => {
  setup(fileLook([10, 20]))
  const border = within(headerRow()).getAllByRole('columnheader')[1].lastElementChild as HTMLElement

  fireEvent.pointerDown(border, { clientX: 100 })
  fireEvent.pointerMove(window, { clientX: 130 })
  fireEvent.pointerUp(window)

  expect(widthOf(within(headerRow()).getAllByRole('columnheader')[1])).toBe(106)
  expect(widthOf(within(firstRow()).getAllByRole('cell')[0])).toBe(106)
})

test('file_widths_keep_header_and_body_aligned_while_scrolling_horizontally', () => {
  const table = setup(wide)

  scrollTo(table, 72 * 1000)

  const first = columnsOf(firstRow())[0]
  expect(first).toBeGreaterThan(900)
  expect(leftSpacer(headerRow())).toBe(leftSpacer(firstRow()))
  expect(leftSpacer(firstRow())).toBe(first * 76)
  expect(within(headerRow()).getAllByRole('columnheader').slice(1).map(widthOf)).toEqual(within(firstRow()).getAllByRole('cell').map(widthOf))
})

const tableLook = (headerRows: number[]): NonNullable<TableInfo['sheetLook']> => ({ ...fileLook([]), headerRows })
const numberOf = (row: number) => screen.getAllByRole('row')[row].querySelector('[role="rowheader"]') as HTMLElement

test('a_row_in_header_rows_has_a_marked_number_with_an_accessible_name', () => {
  setup(tableLook([2]))

  expect(screen.getByRole('rowheader', { name: 'Linha 2: cabeçalho de tabela' })).toHaveClass('font-semibold', 'text-tx-1')
  expect(screen.getAllByRole('rowheader', { name: /cabeçalho de tabela/ })).toHaveLength(1)
})

test('a_row_outside_header_rows_keeps_the_default_number', () => {
  setup(tableLook([2]))

  expect(numberOf(1)).toHaveAccessibleName('1')
  expect(numberOf(1)).toHaveClass('text-tx-8')
  expect(numberOf(1)).not.toHaveClass('font-semibold')
})

test('no_row_is_marked_without_a_sheet_look', () => {
  setup()

  expect(screen.queryByRole('rowheader', { name: /cabeçalho de tabela/ })).not.toBeInTheDocument()
})

test('the_mark_of_a_table_header_is_named_in_english', async () => {
  await i18n.changeLanguage('en')
  setup(tableLook([2]))

  expect(screen.getByRole('rowheader', { name: 'Row 2: table header' })).toBeInTheDocument()
})

const headerWidths = () => within(headerRow()).getAllByRole('columnheader').slice(1, 3).map(widthOf)

// A boolean is the one cell whose text, and so its width, follows the language.
const booleanRow: TableCell[] = names.map(() => ({ kind: 'Boolean', truncated: false, text: 'true' }))

test('changing the language resizes the columns that were not dragged', async () => {
  await i18n.changeLanguage('en')
  setup(null, [booleanRow])
  const before = headerWidths()

  await act(() => i18n.changeLanguage('pt-BR'))

  expect(before).toEqual([64, 64])
  expect(headerWidths()).toEqual([92, 92])
})

test('a dragged column keeps its width', async () => {
  await i18n.changeLanguage('en')
  setup(null, [booleanRow])
  const border = within(headerRow()).getAllByRole('columnheader')[1].lastElementChild as HTMLElement
  fireEvent.pointerDown(border, { clientX: 100 })
  fireEvent.pointerMove(window, { clientX: 140 })
  fireEvent.pointerUp(window)

  await act(() => i18n.changeLanguage('pt-BR'))

  expect(headerWidths()).toEqual([104, 92])
})
