import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// The controls of tables, images and books in the bar of the document
// (Design/specs/05-document-view.md, 5.1). jsdom has no layout: a chapter is
// three columns wide.

const file = (id: string, name: string, format: Document['format']): Document => ({ ...ROOT.documents[0], id, name, format })
const SHEET = file('d-sheet', 'Vendas.csv', 'csv')
const PHOTO = file('d-photo', 'Foto.jpg', 'jpeg')
const BOOK = file('d-epub', 'Livro.epub', 'epub')
const viewOf = (document: Document, size: [number, number] | null = null) => ({ document, folders: [], derived: false, conversionTargets: [], position: null, width: size?.[0] ?? null, height: size?.[1] ?? null })
const VIEWS: Record<string, ReturnType<typeof viewOf>> = { 'd-sheet': viewOf(SHEET), 'd-photo': viewOf(PHOTO, [4032, 3024]), 'd-epub': viewOf(BOOK) }

const COLUMN = 608
const GAP = 40
const chapter = { layout: 'Reflowable' as const, width: null, height: null }
const book = { chapters: [chapter, chapter, chapter], toc: [{ label: 'Início', chapter: 1, anchor: null, children: [] }], position: null }
const CHAPTER_HTML = '<p><a href="https://example.com">Elo</a> Texto</p><aside><p>Nota do livro</p></aside><details><summary>Texto da imagem</summary><p>Lido</p></details>'
const fixedChapter = { layout: 'Fixed' as const, width: 600, height: 800 }
const table = (hasHeader: boolean): TableInfo => ({
  encoding: 'Utf8',
  separator: 'Comma',
  hasHeader,
  headerGuessed: true,
  columns: ['Produto'],
  rows: { rows: [[{ text: 'Caneta', truncated: false, kind: 'Text' }]], counted: 1, complete: true, failedAfterRow: null },
  position: null,
  sheets: null,
  sheet: null,
  sheetTooLarge: null,
  sheetLook: null,
})

beforeEach(() => {
  Object.assign(URL, { createObjectURL: () => 'blob:foto', revokeObjectURL: () => undefined })
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(800)
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(600)
  vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(3 * (COLUMN + GAP) - GAP)
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

afterEach(() => vi.restoreAllMocks())

async function renderApp(reading: Partial<EpubReading> = {}, chapterOf: (chapter: number) => unknown = () => ({ html: CHAPTER_HTML, css: '' }), opened = book) {
  const calls = mockCommands(
    workspaceCommands({
      list_dir: () => ({ folders: [], documents: [SHEET, PHOTO, BOOK] }),
      open_document: (args: unknown) => VIEWS[(args as { id: string }).id],
      open_table: () => table(true),
      set_table_header: () => table(false),
      close_table: () => null,
      open_epub: () => opened,
      epub_chapter: (args: unknown) => chapterOf((args as { chapter: number }).chapter),
      close_epub: () => null,
      save_position: () => null,
    }),
  )
  const user = userEvent.setup()
  render(<App preferences={{ ...DEFAULT_PREFERENCES, epub_reading: { ...DEFAULT_PREFERENCES.epub_reading, ...reading } }} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await sidebar.findByRole('button', { name: SHEET.name })
  const open = ({ name }: Document) => user.click(sidebar.getByRole('button', { name }))
  return { calls, user, open }
}

const bar = () => within(screen.getByTestId('header-bar'))
const headerToggle = () => bar().queryByRole('button', { name: pt.table.headerToggle })
const pageField = () => bar().queryByRole('textbox', { name: pt.document.page })

test('a table shows its rows and the header toggle in the bar', async () => {
  const { calls, user, open } = await renderApp()
  await open(SHEET)

  expect(await waitFor(() => bar().getByText('1 linhas'))).toBeInTheDocument()
  expect(headerToggle()).toHaveAttribute('aria-pressed', 'true')
  await user.click(headerToggle() as HTMLElement)

  await waitFor(() => expect(headerToggle()).toHaveAttribute('aria-pressed', 'false'))
  expect(calls).toContainEqual({ cmd: 'set_table_header', args: expect.objectContaining({ id: 'd-sheet', hasHeader: false }) })
})

test('a photo shows its dimensions in the bar', async () => {
  const { open } = await renderApp()
  await open(PHOTO)

  expect(await waitFor(() => bar().getByText('4.032 × 3.024'))).toBeInTheDocument()
  expect(pageField()).toBeNull()
})

test('a book shows the chapter and the page field', async () => {
  const { open } = await renderApp()
  await open(BOOK)

  await waitFor(() => expect(pageField()).toHaveValue('1'))
  expect(bar().getByText('Capítulo 1 de 3')).toBeInTheDocument()
  expect(bar().getByText('de 3')).toBeInTheDocument()
  expect(bar().getByRole('button', { name: pt.epub.reading.title })).toBeInTheDocument()
  expect(bar().getByRole('button', { name: pt.epub.toc })).toBeInTheDocument()
})

test('scrolling mode has no page field', async () => {
  const { calls, open } = await renderApp({ flow: 'scrolled' })
  await open(BOOK)

  await waitFor(() => expect(calls.some(({ cmd }) => cmd === 'epub_chapter')).toBe(true))
  await waitFor(() => expect(document.querySelector('.epub-host')?.shadowRoot?.textContent).toContain('Texto'))
  expect(bar().getByText('Capítulo 1 de 3')).toBeInTheDocument()
  expect(pageField()).toBeNull()
})

test('typing a page of a book goes to it', async () => {
  const { user, open } = await renderApp()
  await open(BOOK)
  await waitFor(() => expect(pageField()).toHaveValue('1'))

  await user.type(pageField() as HTMLElement, '3{Enter}', { initialSelectionStart: 0, initialSelectionEnd: 1 })

  await waitFor(() => expect(pageField()).toHaveValue('3'))
  const content = document.querySelector('.epub-host')?.shadowRoot?.querySelector('.folio-book') as HTMLElement
  expect(content.style.transform).toBe(`translateX(-${2 * (COLUMN + GAP)}px)`)
})

test('another document does not show the controls of the last one', async () => {
  const { open } = await renderApp()
  await open(SHEET)
  await waitFor(() => expect(headerToggle()).not.toBeNull())

  await open(PHOTO)
  await waitFor(() => expect(bar().getByText('4.032 × 3.024')).toBeInTheDocument())
  expect(headerToggle()).toBeNull()
  expect(bar().queryByText('1 linhas')).toBeNull()

  await open(BOOK)
  await waitFor(() => expect(pageField()).toHaveValue('1'))
  expect(bar().queryByText('4.032 × 3.024')).toBeNull()

  await open(SHEET)
  await waitFor(() => expect(headerToggle()).not.toBeNull())
  expect(pageField()).toBeNull()
  expect(bar().queryByText('Capítulo 1 de 3')).toBeNull()
  expect(bar().queryByRole('button', { name: pt.epub.reading.title })).toBeNull()
})

const shadow = () => document.querySelector('.epub-host')?.shadowRoot as ShadowRoot
const content = () => shadow().querySelector('.folio-book') as HTMLElement
const bookPage = () => document.querySelector('.epub-host')?.parentElement?.parentElement as HTMLElement
const turnedTo = (page: number) => `translateX(-${(page - 1) * (COLUMN + GAP)}px)`

// The page of the book is 800px wide: a click at its right turns forward.
const clickForward = () => fireEvent.click(bookPage(), { clientX: 790 })

async function openBook(chapterOf?: (chapter: number) => unknown, opened?: typeof book) {
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 800, 600))
  const app = await renderApp({}, chapterOf, opened)
  await app.open(BOOK)
  await waitFor(() => expect(pageField()).toHaveValue('1'))
  return app
}

async function typeWithoutLeaving(user: ReturnType<typeof userEvent.setup>, page: string) {
  await user.type(pageField() as HTMLElement, page, { initialSelectionStart: 0, initialSelectionEnd: 1 })
}

test('a click on a link of a book discards what was typed', async () => {
  const { user } = await openBook()
  await typeWithoutLeaving(user, '3')

  await user.click(shadow().querySelector('a') as HTMLElement)

  expect(pageField()).toHaveValue('1')
  expect(content().style.transform).not.toBe(turnedTo(3))
})

test('clicking the book to leave the page field does not turn one more page', async () => {
  const { user } = await openBook()
  await typeWithoutLeaving(user, '2')

  await user.pointer({ keys: '[MouseLeft]', target: bookPage(), coords: { clientX: 790 } })

  expect(pageField()).toHaveValue('2')
  expect(content().style.transform).toBe(turnedTo(2))
  await user.pointer({ keys: '[MouseLeft]', target: bookPage(), coords: { clientX: 790 } })
  expect(content().style.transform).toBe(turnedTo(3))
})

test('the place of the page field is kept while a chapter is coming', async () => {
  let arrive = () => {}
  const later = new Promise((done) => (arrive = () => done({ html: CHAPTER_HTML, css: '' })))
  await openBook((number) => (number === 2 ? later : { html: CHAPTER_HTML, css: '' }))
  const field = pageField() as HTMLElement
  field.focus()

  clickForward()
  clickForward()
  clickForward()

  await waitFor(() => expect(bar().getByText('Capítulo 2 de 3')).toBeInTheDocument())
  expect(field).toBeInTheDocument()
  expect(field).toHaveValue('')
  expect(field).toHaveFocus()
  arrive()
  await waitFor(() => expect(field).toHaveValue('1'))
  expect(field).toHaveFocus()
})

test('the keys of the open table of contents do not turn the book', async () => {
  const { user } = await openBook()
  const before = content().style.transform
  await user.click(bar().getByRole('button', { name: pt.epub.toc }))

  await user.keyboard('{End}{PageDown}{ArrowRight}')

  expect(content().style.transform).toBe(before)
})

test('the header toggle keeps the focus', async () => {
  const { user, open } = await renderApp()
  await open(SHEET)
  await waitFor(() => expect(headerToggle()).not.toBeNull())
  headerToggle()?.focus()

  await user.keyboard('{Enter}')

  await waitFor(() => expect(headerToggle()).toHaveAttribute('aria-pressed', 'false'))
  expect(headerToggle()).toHaveFocus()
})

const inBook = (selector: string) => shadow().querySelector(selector) as HTMLElement

test('a note of a book is no sidebar: clicking it goes to the page typed', async () => {
  const { user } = await openBook()
  await typeWithoutLeaving(user, '3')

  await user.click(inBook('aside p'))

  expect(pageField()).toHaveValue('3')
  expect(content().style.transform).toBe(turnedTo(3))
})

test('a click on a summary of a book discards what was typed', async () => {
  const { user } = await openBook()
  const before = content().style.transform
  await typeWithoutLeaving(user, '3')

  await user.click(inBook('summary'))

  expect(pageField()).toHaveValue('1')
  expect(content().style.transform).toBe(before)
})

test('clicking the book with nothing typed still turns the page', async () => {
  const { user } = await openBook()
  await user.click(pageField() as HTMLElement)

  await user.pointer({ keys: '[MouseLeft]', target: bookPage(), coords: { clientX: 790 } })

  expect(content().style.transform).toBe(turnedTo(2))
})

test('a fixed page of a mixed book never shows the page field', async () => {
  const arrivals: Record<number, () => void> = {}
  const html = { html: CHAPTER_HTML, css: '' }
  const chapterOf = (number: number) => (number === 1 ? html : new Promise((done) => (arrivals[number] = () => done(html))))
  await openBook(chapterOf, { ...book, chapters: [chapter, fixedChapter, fixedChapter] as typeof book.chapters })

  clickForward()
  clickForward()
  clickForward()
  await waitFor(() => expect(arrivals[2]).toBeDefined())
  expect(pageField()).toBeNull()
  arrivals[2]()
  await waitFor(() => expect(bookPage()).toHaveClass('overflow-auto'))
  clickForward()
  await waitFor(() => expect(arrivals[3]).toBeDefined())
  expect(pageField()).toBeNull()
})
