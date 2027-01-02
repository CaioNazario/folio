import { mockWindows } from '@tauri-apps/api/mocks'
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { POLL_MS } from '@/features/table/useTableRows'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import type { TableRows } from '@/lib/bindings/TableRows'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// Acceptance criteria of Design/specs/15-tabela.md that jsdom can prove.

const SHEET: Document = { ...ROOT.documents[0], id: 'd-sheet', name: 'Vendas.csv', format: 'csv' }
const sheetView = { document: SHEET, folders: [], derived: false, conversionTargets: [], position: null, width: null, height: null }
const HEADER_LINE = ['Produto', 'Preço']

const cell = (text: string): TableCell => ({ text, truncated: false, kind: 'Text' })
const lineAt = (line: number) => (line === 0 ? HEADER_LINE : [`nome ${line}`, `valor ${line}`]).map(cell)
const dataAt = (row: number) => lineAt(row + 1)

// `hasHeader` decides whether line 0 of the file is a data row.
function rowsOf(hasHeader: boolean, start: number, count: number, counted: number, complete = true): TableRows {
  const at = hasHeader ? dataAt : lineAt
  const shown = Math.max(0, Math.min(count, counted - start))
  const rows = Array.from({ length: shown }, (_, offset) => at(start + offset))
  return { rows, counted, complete, failedAfterRow: null }
}

function infoOf(hasHeader: boolean, rows: TableRows, position: TableInfo['position'] = null): TableInfo {
  const columns = hasHeader ? HEADER_LINE : ['A', 'B']
  return { encoding: 'Utf8', separator: 'Comma', hasHeader, headerGuessed: true, columns, rows, position, sheets: null, sheet: null, sheetTooLarge: null, sheetLook: null }
}

type Overrides = Parameters<typeof workspaceCommands>[0]

async function openSheet(overrides: Overrides) {
  mockWindows('main')
  const calls = mockCommands(
    workspaceCommands({
      list_dir: () => ({ folders: [], documents: [SHEET] }),
      open_document: () => sheetView,
      close_table: () => null,
      save_position: () => null,
      ...overrides,
    }),
  )
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: 'Vendas.csv' }))
  return { calls, user }
}

const grid = () => screen.findByRole('table', { name: pt.table.label })
const count = (calls: { cmd: string }[], cmd: string) => calls.filter((call) => call.cmd === cmd).length
const rowHeights = () => screen.getAllByRole('rowheader').map((node) => (node as HTMLElement).style.height)

afterEach(() => {
  vi.useRealTimers()
  vi.clearAllMocks()
})

// Lets the count polling run `times` more rounds without waiting in real time.
const tick = (times = 1) => act(() => vi.advanceTimersByTimeAsync(POLL_MS * times))

test('the row total grows while the counting runs and stays fixed once it ends', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true })
  const totals = [1200, 1500, 1800, 2000]
  let polls = 0
  const answer = (start: number, count: number) => {
    const counted = totals[Math.min(polls, totals.length - 1)]
    return rowsOf(true, start, count, counted, counted === 2000)
  }
  const { calls } = await openSheet({
    open_table: () => infoOf(true, rowsOf(true, 0, 200, 1200, false)),
    table_rows: (args: unknown) => {
      const { start, count } = args as { start: number; count: number }
      if (count === 1) polls += 1
      return answer(start, count)
    },
  })

  expect(await screen.findByText('1.200 linhas até agora')).toBeInTheDocument()
  await tick()
  expect(await screen.findByText('1.500 linhas até agora')).toBeInTheDocument()
  await tick()
  expect(await screen.findByText('1.800 linhas até agora')).toBeInTheDocument()
  await tick()
  expect(await screen.findByText('2.000 linhas')).toBeInTheDocument()

  const settled = count(calls, 'table_rows')
  await tick(3)
  expect(count(calls, 'table_rows')).toBe(settled)
  expect(screen.getByText('2.000 linhas')).toBeInTheDocument()
  expect(screen.queryByText(/até agora/)).not.toBeInTheDocument()
})

const topLine = (table: HTMLElement) => {
  const row = Math.round(table.scrollTop / 28)
  const node = table.querySelector(`[aria-rowindex="${row + 2}"]`)
  return Array.from(node?.querySelectorAll('[role="cell"]') ?? []).map((cellNode) => cellNode.textContent)
}

test('toggling the header swaps the file names for A, B and keeps the line at the top', async () => {
  const state = { hasHeader: true }
  const { user } = await openSheet({
    open_table: () => infoOf(true, rowsOf(true, 0, 200, 1000), { kind: 'Row', row: 501 }),
    table_rows: (args: unknown) => {
      const { start, count } = args as { start: number; count: number }
      return rowsOf(state.hasHeader, start, count, state.hasHeader ? 1000 : 1001)
    },
    set_table_header: (args: unknown) => {
      state.hasHeader = (args as { hasHeader: boolean }).hasHeader
      return infoOf(state.hasHeader, rowsOf(state.hasHeader, 0, 200, state.hasHeader ? 1000 : 1001))
    },
  })
  const table = await grid()
  await waitFor(() => expect(topLine(table)).toEqual(['nome 501', 'valor 501']))
  expect(screen.getByRole('columnheader', { name: 'Produto' })).toBeInTheDocument()

  await user.click(screen.getByRole('button', { name: pt.table.headerToggle }))

  expect(await screen.findByRole('columnheader', { name: 'A' })).toBeInTheDocument()
  expect(screen.getByRole('columnheader', { name: 'B' })).toBeInTheDocument()
  expect(screen.queryByRole('columnheader', { name: 'Produto' })).not.toBeInTheDocument()
  await waitFor(() => expect(topLine(table)).toEqual(['nome 501', 'valor 501']))

  await user.click(screen.getByRole('button', { name: pt.table.headerToggle }))

  expect(await screen.findByRole('columnheader', { name: 'Produto' })).toBeInTheDocument()
  await waitFor(() => expect(topLine(table)).toEqual(['nome 501', 'valor 501']))
})

const everything = (counted = 1000) => ({
  open_table: () => infoOf(true, rowsOf(true, 0, 200, counted)),
  table_rows: (args: unknown) => {
    const { start, count } = args as { start: number; count: number }
    return rowsOf(true, start, count, counted)
  },
})

test('the header and the row numbers are sticky, and the first row is numbered 1', async () => {
  await openSheet(everything())
  await grid()

  const header = screen.getAllByRole('row')[0]
  expect(header.className).toContain('sticky')
  expect(header.className).toContain('top-0')
  expect(screen.getByRole('rowheader', { name: '1' }).className).toContain('sticky')
  expect(screen.getByRole('rowheader', { name: '1' }).className).toContain('left-0')
  expect(within(header).getByRole('columnheader', { name: pt.table.rowNumber }).className).toContain('sticky')
})

test('the header and the numbering stay in the document after scrolling to the end', async () => {
  await openSheet(everything(1_000_000))
  const table = await grid()

  fireEvent.scroll(table, { target: { scrollTop: 28 * 999_990 } })

  expect(await screen.findByRole('rowheader', { name: '999.991' })).toBeInTheDocument()
  expect(screen.getByRole('columnheader', { name: 'Produto' })).toBeInTheDocument()
  expect(screen.getByText('1.000.000 linhas')).toBeInTheDocument()
})

test('the table colors come from tokens, with no fixed color in the grid', async () => {
  await openSheet(everything())
  const table = await grid()

  const html = table.outerHTML
  expect(html).not.toMatch(/-\[#|color:\s*#/)
  expect(html).not.toMatch(/(rgb|hsl)a?\(/)
  expect(table.className).toContain('bg-surf-1')
})

type OsInternals = { __TAURI_OS_PLUGIN_INTERNALS__?: { platform: string } }

beforeEach(() => {
  ;(window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__ = undefined
})

afterEach(() => {
  delete (window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__
  Object.defineProperty(window, 'innerWidth', { configurable: true, value: 1024 })
})

function useAndroidDrawer() {
  ;(window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__ = { platform: 'android' }
  Object.defineProperty(window, 'innerWidth', { configurable: true, value: 393 })
}

async function openOnAndroid() {
  const calls = mockCommands(workspaceCommands({ list_dir: () => ({ folders: [], documents: [SHEET] }), open_document: () => sheetView, close_table: () => null, save_position: () => null, ...everything() }))
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await user.click(await screen.findByRole('button', { name: pt.shell.openMenu }))
  const sidebar = within(screen.getByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: 'Vendas.csv' }))
  return { calls, user }
}

const touches = (a: number, b: number) => ({ touches: [{ clientX: 0, clientY: 0 }, { clientX: a, clientY: b }] })

test('on Android the rows are 44px tall and a pinch changes the row height with the zoom', async () => {
  useAndroidDrawer()
  await openOnAndroid()
  const table = await grid()
  expect(new Set(rowHeights())).toEqual(new Set(['44px']))

  fireEvent.touchStart(table, touches(100, 0))
  fireEvent.touchMove(table, touches(200, 0))

  await waitFor(() => expect(Number.parseInt(rowHeights()[0])).toBeGreaterThan(44))
})

test('a click on the table hides the header shown in fullscreen', async () => {
  const { user } = await openSheet({
    open_table: () => infoOf(true, rowsOf(true, 0, 200, 3)),
    table_rows: () => rowsOf(true, 0, 200, 3),
    'plugin:window|set_fullscreen': () => null,
    'plugin:window|is_fullscreen': () => true,
  })
  const table = await grid()
  await user.keyboard('{F11}')
  fireEvent.click(screen.getByTestId('top-strip'))

  fireEvent.click(table)

  expect(screen.getByTestId('header-bar')).toHaveAttribute('inert')
})
