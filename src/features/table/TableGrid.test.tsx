import { fireEvent, screen, within } from '@testing-library/react'
import { createRef } from 'react'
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

function setup() {
  const rows = {
    rows: [rowOf(0), rowOf(1)],
    counted: 2,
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
    sheetLook: null,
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
afterEach(() => vi.restoreAllMocks())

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
