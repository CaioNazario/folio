import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import type { TableRows } from '@/lib/bindings/TableRows'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// CSV and TSV in the stage (Design/specs/15-tabela.md).

const SHEET: Document = { ...ROOT.documents[0], id: 'd-sheet', name: 'Vendas.csv', format: 'csv' }
const SHEET_ROOT = { folders: [], documents: [SHEET] }
const sheetView = { document: SHEET, folders: [], derived: false, conversionTargets: [], position: null, width: null, height: null }

const cell = (text: string, truncated = false): TableCell => ({ text, truncated, kind: 'Text' })
const rowAt = (index: number): TableCell[] => [cell(`nome ${index + 1}`), cell(`valor ${index + 1}`)]
const range = (start: number, count: number) => Array.from({ length: count }, (_, offset) => rowAt(start + offset))

function rows(start: number, count: number, extra: Partial<TableRows> = {}): TableRows {
  const counted = extra.counted ?? 1000
  const shown = Math.max(0, Math.min(count, counted - start))
  return { rows: range(start, shown), counted, complete: true, failedAfterRow: null, ...extra }
}

function info(extra: Partial<TableInfo> & { counting?: Partial<TableRows> } = {}): TableInfo {
  const { counting, ...rest } = extra
  return {
    encoding: 'Utf8',
    separator: 'Comma',
    hasHeader: true,
    headerGuessed: true,
    columns: ['Produto', 'Preço'],
    rows: rows(0, 200, counting),
    position: null,
    sheets: null,
    sheet: null,
    sheetTooLarge: null,
    sheetLook: null,
    ...rest,
  }
}

type Overrides = Parameters<typeof workspaceCommands>[0]

async function openSheet(overrides: Overrides = {}) {
  const calls = mockCommands(
    workspaceCommands({
      list_dir: () => SHEET_ROOT,
      open_document: () => sheetView,
      open_table: () => info(),
      table_rows: (args: unknown) => {
        const { start, count } = args as { start: number; count: number }
        return rows(start, count)
      },
      set_table_header: () => info({ hasHeader: false, columns: ['A', 'B'] }),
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
const callsOf = (calls: { cmd: string }[], cmd: string) => calls.filter((call) => call.cmd === cmd)

afterEach(() => vi.clearAllMocks())

test('opens the table with the header and the first rows', async () => {
  const { calls } = await openSheet()

  await grid()
  expect(screen.getByRole('columnheader', { name: 'Produto' })).toBeInTheDocument()
  expect(screen.getByText('nome 1')).toBeInTheDocument()
  expect(screen.getByRole('rowheader', { name: '1' })).toBeInTheDocument()
  expect(callsOf(calls, 'open_table')).toEqual([{ cmd: 'open_table', args: { id: 'd-sheet' } }])
})

test('shows the row count once the counting is complete', async () => {
  await openSheet()

  expect(await screen.findByText('1.000 linhas')).toBeInTheDocument()
})

test('shows the count so far while counting and the final count when it ends', async () => {
  let polls = 0
  await openSheet({
    open_table: () => info({ counting: { counted: 1200, complete: false } }),
    table_rows: (args: unknown) => {
      const { start, count } = args as { start: number; count: number }
      polls += 1
      return rows(start, count, { counted: 1500, complete: polls > 1 })
    },
  })

  expect(await screen.findByText('1.200 linhas até agora')).toBeInTheDocument()
  expect(await screen.findByText('1.500 linhas', {}, { timeout: 4000 })).toBeInTheDocument()
})

test('asks for the chunk that scrolling reaches', async () => {
  const { calls } = await openSheet()
  const table = await grid()

  fireEvent.scroll(table, { target: { scrollTop: 28 * 500 } })

  await waitFor(() => expect(callsOf(calls, 'table_rows')).toContainEqual({ cmd: 'table_rows', args: { id: 'd-sheet', start: 400, count: 200 } }))
  expect(await screen.findByText('nome 501')).toBeInTheDocument()
  expect(screen.queryByText('nome 1')).not.toBeInTheDocument()
})

test('keeps only the rows near the screen in the document', async () => {
  await openSheet()
  await grid()

  expect(screen.getAllByRole('row').length).toBeLessThan(100)
})

test('toggling the header calls set_table_header and shows A, B', async () => {
  const { calls, user } = await openSheet()
  await grid()

  await user.click(screen.getByRole('button', { name: pt.table.headerToggle }))

  expect(await screen.findByRole('columnheader', { name: 'A' })).toBeInTheDocument()
  expect(callsOf(calls, 'set_table_header')).toEqual([{ cmd: 'set_table_header', args: { id: 'd-sheet', hasHeader: false } }])
  expect(screen.getByRole('button', { name: pt.table.headerToggle })).toHaveAttribute('aria-pressed', 'false')
})

test('says where the reading failed and keeps the rows before it', async () => {
  await openSheet({ open_table: () => info({ counting: { counted: 120, failedAfterRow: 120 } }) })

  expect(await screen.findByText('Não foi possível ler o arquivo depois da linha 120')).toBeInTheDocument()
  expect(screen.getByText('nome 1')).toBeInTheDocument()
})

test('says the file has no rows', async () => {
  await openSheet({ open_table: () => info({ counting: { counted: 0, rows: [] } as Partial<TableRows> }) })

  expect(await screen.findByText(pt.table.empty)).toBeInTheDocument()
})

test('marks a cut field with an ellipsis and a title', async () => {
  await openSheet({ open_table: () => info({ counting: { rows: [[cell('começo longo', true), cell('x')]] } }) })

  const cut = await screen.findByText('começo longo…')
  expect(cut).toHaveAttribute('title', pt.table.fieldCut)
})

const SHEETS = [{ number: 0, name: 'Receitas' }, { number: 1, name: 'Despesas' }]

test('a repeated answer for the same sheet keeps the rows on screen', async () => {
  const answers: (() => void)[] = []
  // From the second answer on, no row comes again: only the ones at hand show.
  let repeated = false
  const sheetOf = (sheet: number) => info({ sheets: SHEETS, sheet })
  const { calls, user } = await openSheet({
    open_table: (args: unknown) => {
      const { sheet } = args as { sheet?: number }
      return sheet === undefined ? sheetOf(0) : new Promise((done) => answers.push(() => done(sheetOf(sheet))))
    },
    table_rows: (args: unknown) => {
      const { start, count } = args as { start: number; count: number }
      return repeated ? new Promise(() => {}) : rows(start, count)
    },
  })
  await grid()
  await user.dblClick(screen.getByRole('tab', { name: 'Despesas' }))
  await waitFor(() => expect(answers).toHaveLength(2))
  act(() => answers[0]())
  await waitFor(() => expect(screen.getByRole('tab', { name: 'Despesas' })).toHaveAttribute('aria-selected', 'true'))
  fireEvent.scroll(await grid(), { target: { scrollTop: 28 * 500 } })
  expect(await screen.findByText('nome 501')).toBeInTheDocument()

  repeated = true
  await act(async () => answers[1]())

  expect(screen.getByText('nome 501')).toBeInTheDocument()
  expect(callsOf(calls, 'open_table')).toHaveLength(3)
})

test('a reloaded document starts its rows over', async () => {
  let opened = 0
  await openSheet({
    open_table: () => info({ counting: opened++ === 0 ? {} : { counted: 5 } }),
    table_rows: () => {
      throw { kind: 'DocumentChanged', id: 'd-sheet' }
    },
  })

  fireEvent.scroll(await grid(), { target: { scrollTop: 28 * 500 } })

  expect(await screen.findByText('5 linhas')).toBeInTheDocument()
})

test('saves the position and reopens the document when the file changed', async () => {
  const { calls } = await openSheet({
    table_rows: () => {
      throw { kind: 'DocumentChanged', id: 'd-sheet' }
    },
  })
  const table = await grid()

  fireEvent.scroll(table, { target: { scrollTop: 28 * 500 } })

  await waitFor(() => expect(callsOf(calls, 'open_table')).toHaveLength(2))
  expect(callsOf(calls, 'save_position')).toContainEqual({ cmd: 'save_position', args: { id: 'd-sheet', position: { kind: 'Row', row: 501 } } })
})

test('opens at the saved row', async () => {
  await openSheet({ open_table: () => info({ position: { kind: 'Row', row: 501 } }) })

  expect(await screen.findByText('nome 501')).toBeInTheDocument()
})

test('saves the row at the top when the document closes', async () => {
  const { calls, user } = await openSheet()
  const table = await grid()
  fireEvent.scroll(table, { target: { scrollTop: 28 * 10 } })

  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  await waitFor(() => expect(callsOf(calls, 'save_position')).toContainEqual({ cmd: 'save_position', args: { id: 'd-sheet', position: { kind: 'Row', row: 11 } } }))
})

test('closes the table when leaving the document', async () => {
  const { calls, user } = await openSheet()
  await grid()

  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  await waitFor(() => expect(callsOf(calls, 'close_table')).toEqual([{ cmd: 'close_table', args: { id: 'd-sheet' } }]))
})

const sheetProperties: DocumentProperties = {
  document: SHEET,
  location: [],
  metadata: { title: null, author: null, subject: null, keywords: [], createdAt: null, modifiedAt: null, pages: null, extra: { columns: 2, separator: 'Semicolon', encoding: 'Windows1252', header: true, rows: 1234 } },
  convertedFrom: null,
  derivatives: [],
}

test('properties show columns, separator, encoding, header and rows', async () => {
  const { user } = await openSheet({ get_properties: () => sheetProperties })
  await grid()
  await user.click(screen.getByRole('button', { name: pt.document.more }))
  await user.click(screen.getByRole('menuitem', { name: pt.document.properties }))

  const labels = pt.document.propertiesDialog.extra
  const dialog = within(await screen.findByRole('dialog', { name: pt.document.properties }))
  const value = (label: string) => dialog.getByText(label, { selector: 'dt' }).nextElementSibling?.textContent
  expect(value(labels.columns)).toBe('2')
  expect(value(labels.separator)).toBe('Ponto e vírgula')
  expect(value(labels.encoding)).toBe('Windows-1252')
  expect(value(labels.header)).toBe('Sim')
  expect(value(labels.rows)).toBe('1.234')
})

// Tables too tall for a real scroll: the scrollbar becomes proportional.
const HUGE = 50_000_000
const hugeCommands = (position: unknown = null) => ({
  open_table: () => info({ position: position as TableInfo['position'], counting: { counted: HUGE } }),
  table_rows: (args: unknown) => {
    const { start, count } = args as { start: number; count: number }
    return rows(start, count, { counted: HUGE })
  },
})

test('reaches the last row of a table with millions of rows', async () => {
  const { calls } = await openSheet(hugeCommands())
  const table = await grid()

  fireEvent.scroll(table, { target: { scrollTop: 15_000_000 - 600 } })

  expect(await screen.findByRole('rowheader', { name: '50.000.000' })).toBeInTheDocument()
  await waitFor(() => expect(callsOf(calls, 'table_rows')).toContainEqual({ cmd: 'table_rows', args: { id: 'd-sheet', start: 49_999_800, count: 200 } }))
})

test('keeps the spacer under the cap and the first rows in place on a huge table', async () => {
  await openSheet(hugeCommands())
  const table = await grid()

  expect((table.firstElementChild as HTMLElement).style.height).toBe('15000000px')
  expect(screen.getByRole('rowheader', { name: '1' })).toBeInTheDocument()
})

test('opens a huge table at the saved row', async () => {
  await openSheet(hugeCommands({ kind: 'Row', row: 25_000_001 }))

  expect(await screen.findByText('nome 25000001')).toBeInTheDocument()
})

test('keeps the real height of a table below the cap', async () => {
  await openSheet()
  const table = await grid()

  expect((table.firstElementChild as HTMLElement).style.height).toBe(`${1001 * 28}px`)
})

test('asks for the rest of a chunk the core gave in part', async () => {
  const { calls } = await openSheet({
    table_rows: (args: unknown) => {
      const { start, count } = args as { start: number; count: number }
      // A wide table: the core gives at most 50 rows per answer.
      return rows(start, Math.min(count, 50))
    },
  })
  const table = await grid()

  fireEvent.scroll(table, { target: { scrollTop: 28 * 500 } })

  await waitFor(() => expect(callsOf(calls, 'table_rows')).toContainEqual({ cmd: 'table_rows', args: { id: 'd-sheet', start: 450, count: 150 } }))
  expect(await screen.findByText('nome 501')).toBeInTheDocument()
})
