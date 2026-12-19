import { render, screen, waitFor, within, fireEvent } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { CellKind } from '@/lib/bindings/CellKind'
import type { Document } from '@/lib/bindings/Document'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import type { TableRows } from '@/lib/bindings/TableRows'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// XLSX and ODS in the stage (Design/specs/15-tabela.md, "Abas").

const BOOK: Document = { ...ROOT.documents[0], id: 'd-book', name: 'Pasta.xlsx', format: 'xlsx' }
const viewOf = (document: Document) => ({ document, folders: [], derived: false, conversionTargets: [], position: null, width: null, height: null })
const SHEETS = [
  { number: 1, name: 'Vendas' },
  { number: 2, name: 'Estoque' },
  { number: 3, name: 'Notas' },
]

const cell = (text: string, kind: CellKind = 'Text'): TableCell => ({ text, truncated: false, kind })
const rowOf = (sheet: number, index: number): TableCell[] => [cell(`s${sheet}-${index + 1}`), cell(`${index + 1}`, 'Number')]

function rowsOf(sheet: number, start: number, count: number, counted = 1000): TableRows {
  const shown = Math.max(0, Math.min(count, counted - start))
  const rows = Array.from({ length: shown }, (_, offset) => rowOf(sheet, start + offset))
  return { rows, counted, complete: true, failedAfterRow: null }
}

type Setup = { counted?: Record<number, number>; headers?: Record<number, boolean>; extra?: (sheet: number) => Partial<TableInfo> }

// A workbook of three sheets; each answers with its own rows and header.
function workbook({ counted = {}, headers = {}, extra = () => ({}) }: Setup = {}) {
  const header = { 1: true, 2: true, 3: true, ...headers } as Record<number, boolean>
  const infoOf = (sheet: number): TableInfo => ({
    encoding: null,
    separator: null,
    hasHeader: header[sheet],
    headerGuessed: false,
    columns: header[sheet] ? [sheet === 2 ? 'Descrição completa do produto' : `Aba ${sheet}`, 'Valor'] : ['A', 'B'],
    rows: rowsOf(sheet, 0, 200, counted[sheet]),
    position: null,
    sheets: SHEETS,
    sheet,
    sheetTooLarge: null,
    sheetLook: null,
    ...extra(sheet),
  })
  return {
    infoOf,
    commands: {
      open_table: (args: unknown) => infoOf((args as { sheet?: number }).sheet ?? 1),
      table_rows: (args: unknown) => {
        const { sheet, start, count } = args as { sheet: number; start: number; count: number }
        return rowsOf(sheet, start, count, counted[sheet])
      },
      set_table_header: (args: unknown) => {
        const { sheet, hasHeader } = args as { sheet: number; hasHeader: boolean }
        header[sheet] = hasHeader
        return infoOf(sheet)
      },
    },
  }
}

type Overrides = Parameters<typeof workspaceCommands>[0]

async function openBook(overrides: Overrides = {}, document: Document = BOOK) {
  const calls = mockCommands(
    workspaceCommands({
      list_dir: () => ({ folders: [], documents: [document] }),
      open_document: () => viewOf(document),
      close_table: () => null,
      save_position: () => null,
      show_document_in_folder: () => null,
      ...workbook().commands,
      ...overrides,
    }),
  )
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: document.name }))
  return { calls, user }
}

const callsOf = (calls: { cmd: string }[], cmd: string) => calls.filter((call) => call.cmd === cmd)
const tab = (name: string) => screen.getByRole('tab', { name })
const selected = () => screen.getAllByRole('tab').filter((item) => item.getAttribute('aria-selected') === 'true').map((item) => item.textContent)
const rowNumbers = () => screen.getAllByRole('rowheader').map((item) => item.textContent)

afterEach(() => vi.clearAllMocks())

test('tab bar is hidden with a single sheet and for a csv', async () => {
  const one = workbook({ extra: () => ({ sheets: [SHEETS[0]] }) })
  await openBook(one.commands)
  expect(await screen.findByRole('table', { name: pt.table.label })).toBeInTheDocument()
  expect(screen.queryByRole('tablist')).not.toBeInTheDocument()
})

test('tab bar is hidden for a csv', async () => {
  const csv: Document = { ...BOOK, id: 'd-csv', name: 'Vendas.csv', format: 'csv' }
  const plain = workbook({ extra: () => ({ sheets: null, sheet: null }) })
  await openBook(plain.commands, csv)
  expect(await screen.findByRole('table', { name: pt.table.label })).toBeInTheDocument()
  expect(screen.queryByRole('tablist')).not.toBeInTheDocument()
})

test('tab bar lists the visible sheets with the open one selected', async () => {
  await openBook()

  expect(await screen.findByRole('tablist', { name: pt.table.sheets })).toBeInTheDocument()
  expect(screen.getAllByRole('tab').map((item) => item.textContent)).toEqual(['Vendas', 'Estoque', 'Notas'])
  expect(selected()).toEqual(['Vendas'])
})

test('clicking a tab loads its rows and recomputes the column widths', async () => {
  const { calls, user } = await openBook()
  await screen.findByText('s1-1')
  const before = screen.getAllByRole('columnheader')[1].style.width

  await user.click(tab('Estoque'))

  expect(await screen.findByText('s2-1')).toBeInTheDocument()
  expect(screen.queryByText('s1-1')).not.toBeInTheDocument()
  expect(callsOf(calls, 'open_table')).toContainEqual({ cmd: 'open_table', args: { id: 'd-book', sheet: 2 } })
  expect(screen.getAllByRole('columnheader')[1].style.width).not.toBe(before)
  expect(selected()).toEqual(['Estoque'])
})

test('ctrl page down and up switch to the next and previous sheet', async () => {
  const { user } = await openBook()
  await screen.findByText('s1-1')

  await user.keyboard('{Control>}{PageDown}{/Control}')
  expect(await screen.findByText('s2-1')).toBeInTheDocument()
  await user.keyboard('{Control>}{PageDown}{/Control}')
  expect(await screen.findByText('s3-1')).toBeInTheDocument()
  await user.keyboard('{Control>}{PageUp}{/Control}')

  expect(await screen.findByText('s2-1')).toBeInTheDocument()
  expect(selected()).toEqual(['Estoque'])
})

test('arrow keys move focus between tabs and enter or space opens', async () => {
  const { user } = await openBook()
  await screen.findByText('s1-1')
  tab('Vendas').focus()

  await user.keyboard('{ArrowRight}')
  expect(tab('Estoque')).toHaveFocus()
  await user.keyboard('{Enter}')
  expect(await screen.findByText('s2-1')).toBeInTheDocument()
  await user.keyboard('{ArrowRight}')
  await user.keyboard(' ')

  expect(await screen.findByText('s3-1')).toBeInTheDocument()
})

test('each sheet returns to the top row it had in this session', async () => {
  const { user } = await openBook()
  fireEvent.scroll(await screen.findByRole('table', { name: pt.table.label }), { target: { scrollTop: 28 * 500 } })
  await screen.findByText('s1-501')
  await user.click(tab('Estoque'))
  await screen.findByText('s2-1')

  await user.click(tab('Vendas'))

  expect(await screen.findByText('s1-501')).toBeInTheDocument()
  expect(screen.queryByText('s1-1')).not.toBeInTheDocument()
})

test('header toggle applies to the open sheet only', async () => {
  const { calls, user } = await openBook()
  await user.click(await screen.findByRole('tab', { name: 'Estoque' }))
  await screen.findByText('s2-1')

  await user.click(screen.getByRole('button', { name: pt.table.headerToggle }))
  expect(await screen.findByRole('columnheader', { name: 'A' })).toBeInTheDocument()
  expect(callsOf(calls, 'set_table_header')).toEqual([{ cmd: 'set_table_header', args: { id: 'd-book', sheet: 2, hasHeader: false } }])

  await user.click(tab('Vendas'))
  expect(await screen.findByRole('columnheader', { name: 'Aba 1' })).toBeInTheDocument()
  expect(screen.getByRole('button', { name: pt.table.headerToggle })).toHaveAttribute('aria-pressed', 'true')
})

test('open sheet is saved as a sheet position and restored on reopen', async () => {
  const saved = workbook({ extra: (sheet) => (sheet === 2 ? { position: { kind: 'Sheet', sheet: 2, row: 501 } } : {}) })
  const { calls, user } = await openBook({ ...saved.commands, open_table: (args: unknown) => saved.infoOf((args as { sheet?: number }).sheet ?? 2) })
  expect(await screen.findByText('s2-501')).toBeInTheDocument()

  await user.click(tab('Notas'))
  await screen.findByText('s3-1')
  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  await waitFor(() =>
    expect(callsOf(calls, 'save_position')).toContainEqual({ cmd: 'save_position', args: { id: 'd-book', position: { kind: 'Sheet', sheet: 3, row: 1 } } }),
  )
})

test('empty sheet shows its message and keeps the tab bar', async () => {
  const empty = workbook({ counted: { 2: 0 } })
  const { user } = await openBook(empty.commands)
  await user.click(await screen.findByRole('tab', { name: 'Estoque' }))

  expect(await screen.findByText(pt.table.sheetEmpty)).toBeInTheDocument()
  expect(screen.getByRole('tablist')).toBeInTheDocument()
})

test('sheet too large shows the limit with show in folder and keeps the tab bar', async () => {
  const big = workbook({ extra: (sheet) => (sheet === 2 ? { sheetTooLarge: 5_000_000 } : {}) })
  const { calls, user } = await openBook(big.commands)
  await user.click(await screen.findByRole('tab', { name: 'Estoque' }))

  expect(await screen.findByText(/Esta aba é grande demais para o Folio abrir \(máximo de 5\.000\.000 células\)/)).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.document.showInFolder }))
  expect(callsOf(calls, 'show_document_in_folder')).toHaveLength(1)
  expect(screen.getByRole('tablist')).toBeInTheDocument()
})

test('ods too large shows its message without the tab bar', async () => {
  const ods: Document = { ...BOOK, id: 'd-ods', name: 'Pasta.ods', format: 'ods' }
  await openBook({
    open_table: () => {
      throw { kind: 'SheetTooLarge', maxCells: 5_000_000 }
    },
  }, ods)

  expect(await screen.findByText(/Esta aba é grande demais/)).toBeInTheDocument()
  expect(screen.queryByRole('tablist')).not.toBeInTheDocument()
  expect(screen.getByRole('button', { name: pt.document.showInFolder })).toBeInTheDocument()
})

test('protected xlsx asks for the password and a wrong password says so', async () => {
  const open = workbook()
  const { calls, user } = await openBook({
    ...open.commands,
    open_table: (args: unknown) => {
      const { password } = args as { password?: string | null }
      if (password === 'segredo') return open.infoOf(1)
      throw { kind: password ? 'WrongPassword' : 'PasswordRequired', id: 'd-book' }
    },
  })

  await user.type(await screen.findByLabelText(pt.document.password.label), 'errada')
  await user.click(screen.getByRole('button', { name: pt.document.password.open }))
  await waitFor(() => expect(screen.getByLabelText(pt.document.password.label)).toHaveAttribute('aria-invalid', 'true'))
  expect(screen.getByText(pt.errors.WrongPassword)).toBeInTheDocument()

  await user.clear(screen.getByLabelText(pt.document.password.label))
  await user.type(screen.getByLabelText(pt.document.password.label), 'segredo')
  await user.click(screen.getByRole('button', { name: pt.document.password.open }))

  expect(await screen.findByText('s1-1')).toBeInTheDocument()
  expect(callsOf(calls, 'open_table')).toContainEqual({ cmd: 'open_table', args: { id: 'd-book', password: 'segredo' } })
})

test('a protected ods shows the unsupported protection state', async () => {
  const ods: Document = { ...BOOK, id: 'd-ods', name: 'Pasta.ods', format: 'ods' }
  await openBook({
    open_table: () => {
      throw { kind: 'UnsupportedProtection', id: 'd-ods' }
    },
  }, ods)

  expect(await screen.findByText(pt.errors.UnsupportedProtection)).toBeInTheDocument()
  expect(screen.getByRole('button', { name: pt.document.showInFolder })).toBeInTheDocument()
})

test('spreadsheet row numbers are sheet rows', async () => {
  const { user } = await openBook({ ...workbook({ headers: { 2: false } }).commands })
  await screen.findByText('s1-1')
  expect(rowNumbers().slice(0, 2)).toEqual(['2', '3'])

  await user.click(tab('Estoque'))
  await screen.findByText('s2-1')

  expect(rowNumbers().slice(0, 2)).toEqual(['1', '2'])
})

test('toolbar rows count is exact for the open sheet', async () => {
  const { user } = await openBook(workbook({ counted: { 1: 1000, 2: 37 } }).commands)
  expect(await screen.findByText('1.000 linhas')).toBeInTheDocument()

  await user.click(tab('Estoque'))

  expect(await screen.findByText('37 linhas')).toBeInTheDocument()
  expect(screen.queryByText('1.000 linhas')).not.toBeInTheDocument()
})

test('the vertical wheel scrolls the tab bar sideways', async () => {
  await openBook()
  const bar = await screen.findByRole('tablist')

  fireEvent.wheel(bar, { deltaY: 120 })

  expect(bar.scrollLeft).toBe(120)
})

test('ctrl page down inside a field does not switch the sheet', async () => {
  const open = workbook()
  const { user } = await openBook({
    ...open.commands,
    open_table: (args: unknown) => {
      const { sheet, password } = args as { sheet?: number; password?: string | null }
      if (sheet === 2 && !password) return open.infoOf(2)
      return open.infoOf(sheet ?? 1)
    },
  })
  await screen.findByText('s1-1')
  const field = document.createElement('input')
  document.body.append(field)
  field.focus()

  await user.keyboard('{Control>}{PageDown}{/Control}')

  expect(selected()).toEqual(['Vendas'])
  field.remove()
})

test('a sheet that fails to open shows the failed state and keeps the tab bar', async () => {
  const open = workbook()
  const { user } = await openBook({
    ...open.commands,
    open_table: (args: unknown) => {
      const { sheet } = args as { sheet?: number }
      if (sheet === 2) throw { kind: 'ReadFailed', id: 'd-book' }
      return open.infoOf(sheet ?? 1)
    },
  })
  await screen.findByText('s1-1')
  vi.spyOn(console, 'error').mockImplementation(() => undefined)

  await user.click(tab('Estoque'))

  expect(await screen.findByText(pt.document.stage.failed)).toBeInTheDocument()
  expect(selected()).toEqual(['Estoque'])
  await user.click(tab('Notas'))
  expect(await screen.findByText('s3-1')).toBeInTheDocument()
})

// The look of the cells: each sheet has its own palette, and the first column points to style 0.
const look = (bold: boolean, italic: boolean) => ({ styles: [{ bold, italic, size: null, align: null, checkbox: false }], widths: [], defaultWidth: null, headerRows: [] })
const withStyle = (rows: TableRows): TableRows => ({ ...rows, rows: rows.rows.map(([first, ...rest]) => [{ ...first, style: 0 }, ...rest]) })

function styledBook() {
  const book = workbook({ extra: (sheet) => ({ sheetLook: sheet === 2 ? look(false, true) : look(true, false) }) })
  return {
    ...book.commands,
    open_table: (args: unknown) => {
      const info = book.infoOf((args as { sheet?: number }).sheet ?? 1)
      return { ...info, rows: withStyle(info.rows) }
    },
    table_rows: (args: unknown) => withStyle((book.commands.table_rows as (args: unknown) => TableRows)(args)),
  }
}

test('the same style index gives each sheet its own look', async () => {
  const { user } = await openBook(styledBook())
  expect(await screen.findByText('s1-1')).toHaveClass('font-bold')

  await user.click(tab('Estoque'))

  const second = await screen.findByText('s2-1')
  expect(second).toHaveClass('italic')
  expect(second).not.toHaveClass('font-bold')
})

test('rows loaded by scrolling arrive with their style', async () => {
  await openBook(styledBook())
  fireEvent.scroll(await screen.findByRole('table', { name: pt.table.label }), { target: { scrollTop: 28 * 500 } })

  expect(await screen.findByText('s1-501')).toHaveClass('font-bold')
})

// The first row, styled, moves with the header toggle.
const headerLook = { ...look(true, false) }

function headerBook() {
  const header = { value: true }
  const book = workbook({ extra: () => ({ sheetLook: headerLook }) })
  const withHeader = (): TableInfo => {
    const info = book.infoOf(1)
    return header.value
      ? { ...info, headerCellMetadata: [{ kind: 'Text', truncated: false, style: 0 }, null] }
      : { ...info, hasHeader: false, columns: ['A', 'B'], rows: withStyle(info.rows) }
  }
  return {
    ...book.commands,
    open_table: () => withHeader(),
    set_table_header: (args: unknown) => {
      header.value = (args as { hasHeader: boolean }).hasHeader
      return withHeader()
    },
  }
}

test('the look of the first row follows it between the header and the body', async () => {
  const { user } = await openBook(headerBook())
  expect(await screen.findByRole('columnheader', { name: 'Aba 1' })).toHaveClass('font-bold')

  await user.click(screen.getByRole('button', { name: pt.table.headerToggle }))
  expect(await screen.findByRole('cell', { name: 's1-1' })).toHaveClass('font-bold')

  await user.click(screen.getByRole('button', { name: pt.table.headerToggle }))
  expect(await screen.findByRole('columnheader', { name: 'Aba 1' })).toHaveClass('font-bold')
})

test('column widths of a sheet are not carried to another sheet', async () => {
  const widths = { styles: [], widths: [10, 20], defaultWidth: null, headerRows: [] }
  const book = workbook({ extra: (sheet) => ({ sheetLook: sheet === 1 ? widths : null }) })
  const { user } = await openBook(book.commands)
  const widthOf = (name: string) => Number.parseFloat(screen.getByRole('columnheader', { name }).style.width)
  expect(await screen.findByRole('columnheader', { name: 'Aba 1' })).toBeInTheDocument()
  expect(widthOf('Aba 1')).toBe(72)

  await user.click(tab('Estoque'))
  const second = await screen.findByRole('columnheader', { name: 'Descrição completa do produto' })
  expect(Number.parseFloat(second.style.width)).toBe(Math.round(29 * 7.2 + 20))

  await user.click(tab('Vendas'))
  expect(widthOf('Aba 1')).toBe(72)
})

// A table of Excel at A4: the sheet row numbers stay, the header toggle moves no mark.
function tableBook() {
  const header = { value: false }
  const info = () => workbook({ headers: { 1: header.value }, extra: () => ({ sheetLook: { ...look(false, false), headerRows: [4] } }) }).infoOf(1)
  return {
    ...workbook().commands,
    open_table: () => info(),
    set_table_header: (args: unknown) => {
      header.value = (args as { hasHeader: boolean }).hasHeader
      return info()
    },
  }
}

const marked = () => screen.getAllByRole('rowheader', { name: pt.table.tableHeaderRow.replace('{{row}}', '4') })

test('the header row of an Excel table keeps its mark on row 4 with the fixed header off and on', async () => {
  const { user } = await openBook(tableBook())
  expect(await screen.findByRole('cell', { name: 's1-1' })).toBeInTheDocument()
  expect(screen.getAllByRole('rowheader')[0]).toHaveTextContent('1')
  expect(marked()).toHaveLength(1)

  await user.click(screen.getByRole('button', { name: pt.table.headerToggle }))
  expect(await screen.findByRole('columnheader', { name: 'Aba 1' })).toBeInTheDocument()
  expect(marked()).toHaveLength(1)

  await user.click(screen.getByRole('button', { name: pt.table.headerToggle }))
  expect(await screen.findByRole('columnheader', { name: 'A' })).toBeInTheDocument()
  expect(marked()).toHaveLength(1)
})
