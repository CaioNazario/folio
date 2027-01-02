import { mockWindows } from '@tauri-apps/api/mocks'
import { fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// The Reader's keys with the sidebar of a narrow window (Design/specs/02-layout.md,
// "Recolher a sidebar"). jsdom has no layout: a chapter is three columns wide.

const documentOf = (name: string, format: Document['format']): Document => ({ ...ROOT.documents[0], id: `d-${format}`, name, format })
const viewOf = (document: Document) => ({ document, folders: [], derived: false, conversionTargets: [], position: null, width: null, height: null })
const BOOK = documentOf('Livro.epub', 'epub')
const WORKBOOK = documentOf('Pasta.xlsx', 'xlsx')

const chapter = { kind: 'reflowable', pageWidth: null, pageHeight: null, sizeBytes: 100, characters: 100 } as const
const EPUB_COMMANDS = {
  open_epub: () => ({ chapters: [chapter, chapter], toc: [], position: null }),
  epub_chapter: () => ({ html: '<p>Capítulo</p>', css: '' }),
  close_epub: () => null,
}

const sheets = [{ number: 1, name: 'Vendas' }, { number: 2, name: 'Estoque' }]
const TABLE_COMMANDS = {
  open_table: () => ({ columnCount: 1, bytes: 10, delimiter: null, hasHeader: false, headerGuessed: false, columns: ['A'], rows: { rows: [], counted: 0, complete: true, failedAfterRow: null }, position: null, sheets, sheet: 1, sheetTooLarge: null, sheetLook: null }),
  table_rows: () => ({ rows: [], counted: 0, complete: true, failedAfterRow: null }),
  close_table: () => null,
}

const COLUMNS = 3 * 648 - 40

beforeEach(() => {
  const off = { matches: false, addEventListener: () => {}, removeEventListener: () => {} }
  vi.stubGlobal('matchMedia', (query: string) => ({ ...off, matches: query === '(max-width: 860px)' }))
  vi.stubGlobal('ResizeObserver', class { observe() {} unobserve() {} disconnect() {} })
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(800)
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(600)
  vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(COLUMNS)
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

const showButton = () => screen.getByRole('button', { name: pt.shell.expandSidebar })
const sidebar = () => screen.queryByRole('complementary', { name: pt.shell.sidebar })

async function open(document: Document) {
  mockWindows('main')
  const calls = mockCommands(
    workspaceCommands({ list_dir: () => ({ folders: [], documents: [document] }), open_document: () => viewOf(document), save_position: () => null, 'plugin:window|set_fullscreen': () => null, 'plugin:window|is_fullscreen': () => false, ...EPUB_COMMANDS, ...TABLE_COMMANDS }),
  )
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  await user.click(showButton())
  await user.click(await within(sidebar()!).findByRole('button', { name: document.name }))
  return { calls, user }
}

const page = (number: number) =>
  vi.waitFor(() => {
    expect(screen.getByText('Capítulo 1 de 2')).toBeInTheDocument()
    expect(screen.getByRole('textbox', { name: /^Página/ })).toHaveValue(String(number))
    expect(screen.getByText('de 3')).toBeInTheDocument()
    return screen.getByTestId('header-bar')
  })

test('Space turns the page of a book with the focus back on the show button', async () => {
  const { user } = await open(BOOK)
  await page(1)
  await vi.waitFor(() => expect(showButton()).toHaveFocus())

  await user.keyboard(' ')

  expect(await page(2)).toBeInTheDocument()
  expect(sidebar()).toBeNull()
  await user.keyboard('{Enter}')
  expect(sidebar()).toBeInTheDocument()
})

// What `fireEvent` returns: false when a shortcut took the key.
const press = (key: string, ctrlKey = false) => fireEvent.keyDown(document.activeElement!, { key, ctrlKey })

test('the keys of the Reader do nothing under the sidebar of a narrow window', async () => {
  const { user } = await open(BOOK)
  await page(1)
  await user.click(showButton())

  const taken = [press('PageDown'), press('ArrowRight'), press(' '), press('+', true)]

  expect(taken).toEqual([true, true, true, true])
  expect(press('F11')).toBe(false)
})

test('the sheet keys do nothing under the sidebar of a narrow window', async () => {
  const { user, calls } = await open(WORKBOOK)
  await screen.findByRole('tab', { name: 'Estoque' })
  await user.click(showButton())

  expect(press('PageDown', true)).toBe(true)
  expect(calls.filter(({ cmd }) => cmd === 'open_table')).toHaveLength(1)
})
