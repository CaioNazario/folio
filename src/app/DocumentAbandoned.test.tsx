import { act, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// A book or table left while it was still opening: the core session it gets
// afterwards is released, unless the same document is wanted again.

const BOOK: Document = { ...ROOT.documents[0], id: 'd-epub', name: 'Livro.epub', format: 'epub' }
const SHEET: Document = { ...ROOT.documents[0], id: 'd-sheet', name: 'Vendas.csv', format: 'csv' }

const chapter = { layout: 'Reflowable' as const, width: null, height: null }
const book: EpubBook = { chapters: [chapter], toc: [], position: null }
const table: TableInfo = {
  encoding: 'Utf8',
  separator: 'Comma',
  hasHeader: true,
  headerGuessed: true,
  columns: ['Produto'],
  rows: { rows: [], counted: 0, complete: true, failedAfterRow: null },
  position: null,
  sheets: null,
  sheet: null,
  sheetTooLarge: null,
  sheetLook: null,
}

// Every open stays pending until the test answers it, in call order.
async function openSlowly(file: Document) {
  const pending: ((value: unknown) => void)[] = []
  const open = () => new Promise((resolve) => pending.push(resolve))
  const calls = mockCommands(
    workspaceCommands({
      list_dir: () => ({ folders: [], documents: [file] }),
      open_document: () => ({ document: file, folders: [], derived: false, conversionTargets: [], position: null, width: null, height: null }),
      open_epub: open,
      open_table: open,
      epub_chapter: () => ({ html: '<h1>Título 1</h1>', css: '' }),
      close_epub: () => null,
      close_table: () => null,
      save_position: () => null,
    }),
  )
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  const openFile = async () => user.click(await sidebar.findByRole('button', { name: file.name }))
  const leave = () => user.click(screen.getByRole('button', { name: pt.sidebar.home }))
  const opening = (count: number) => waitFor(() => expect(pending).toHaveLength(count))
  const answer = (index: number, value: unknown) => act(() => new Promise<void>((done) => (pending[index](value), setTimeout(done))))
  await openFile()
  await opening(1)
  return { calls, openFile, leave, opening, answer }
}

const callsOf = (calls: { cmd: string }[], cmd: string) => calls.filter((call) => call.cmd === cmd)
const shownBook = () => document.querySelector('.epub-host')?.shadowRoot?.querySelector('.folio-book h1')

test('closes a book that finishes opening after the reader left it', async () => {
  const { calls, leave, answer } = await openSlowly(BOOK)

  await leave()
  await answer(0, book)

  expect(callsOf(calls, 'close_epub')).toEqual([{ cmd: 'close_epub', args: { id: 'd-epub' } }])
})

test('closes a table that finishes opening after the reader left it', async () => {
  const { calls, leave, answer } = await openSlowly(SHEET)

  await leave()
  await answer(0, table)

  expect(callsOf(calls, 'close_table')).toEqual([{ cmd: 'close_table', args: { id: 'd-sheet' } }])
})

test('keeps a book open when it is reopened while still loading', async () => {
  const { calls, openFile, leave, opening, answer } = await openSlowly(BOOK)

  await leave()
  await openFile()
  await opening(2)
  await answer(0, book)
  await answer(1, book)

  await waitFor(() => expect(shownBook()).toHaveTextContent('Título 1'))
  expect(callsOf(calls, 'close_epub')).toEqual([])
})

test('leaving a book that is still loading keeps its saved position', async () => {
  const { calls, leave, answer } = await openSlowly(BOOK)

  await leave()
  await answer(0, book)

  expect(callsOf(calls, 'save_position')).toEqual([])
})
