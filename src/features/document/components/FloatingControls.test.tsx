import { act, fireEvent, screen } from '@testing-library/react'
import { useState } from 'react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, renderWithProviders } from '@/test-utils'
import type { DocumentActions, OpenDocument, StageContent } from '../types'
import { useReaderState } from '../useReaderState'
import { DocumentView } from './DocumentView'

const doc = (id: string, format: OpenDocument['format']) =>
  ({ id, name: `${id}.${format}`, format, folders: [], conversions: [], derived: false, position: null }) as unknown as OpenDocument

const table: TableInfo = {
  encoding: 'Utf8',
  separator: 'Comma',
  hasHeader: true,
  headerGuessed: true,
  columns: ['Produto'],
  rows: { rows: [[{ text: 'Caneta', truncated: false, kind: 'Text' }]], counted: 1, complete: true, failedAfterRow: null },
  position: null,
  sheets: [
    { number: 1, name: 'Janeiro' },
    { number: 2, name: 'Fevereiro' },
  ],
  sheet: 1,
  sheetTooLarge: null,
  sheetLook: null,
}

const book = { chapters: [{ layout: 'Reflowable' as const, width: null, height: null }], toc: [], position: null }

const CONTENTS: [OpenDocument['format'], StageContent][] = [
  ['txt', { status: 'text', text: 'Texto', truncated: false }],
  ['md', { status: 'html', html: '<p>Texto</p>', truncated: false }],
  ['png', { status: 'image', bytes: new ArrayBuffer(1), width: 10, height: 10 }],
  ['csv', { status: 'table', id: 'd1', info: table }],
  ['epub', { status: 'epub', id: 'd1', book }],
  ['pdf', { status: 'loading' }],
  ['docx', { status: 'failed' }],
]

const actions = Object.fromEntries(
  ['onConvert', 'onRename', 'onShowInFolder', 'onCopyFile', 'onProperties', 'onTrash', 'onRetry', 'onLink', 'onPassword'].map((name) => [name, vi.fn()]),
) as unknown as DocumentActions

type Shown = { document: OpenDocument; content: StageContent }

function View({ document, content }: Shown) {
  const reader = useReaderState()
  return <DocumentView document={document} content={content} reader={reader} actions={actions} />
}

const TEXT: Shown = { document: doc('d1', 'txt'), content: CONTENTS[0][1] }

const button = (name: string) => screen.getByRole('button', { name })
const zoomIn = () => button(pt.document.stage.zoomIn)
const zoomOut = () => button(pt.document.stage.zoomOut)
const flash = () => document.querySelector('[aria-live="polite"]')?.textContent
const wait = (ms: number) => act(() => vi.advanceTimersByTime(ms))

beforeEach(() => {
  vi.useFakeTimers()
  mockCommands({
    table_rows: () => table.rows,
    epub_chapter: () => ({ html: '<p>Texto</p>', css: '' }),
  })
})
afterEach(() => vi.useRealTimers())

test('the zoom shows for a moment when it changes', () => {
  renderWithProviders(<View {...TEXT} />)
  expect(flash()).toBe('')

  fireEvent.click(zoomIn())
  expect(flash()).toBe('110%')
  expect(zoomIn()).toHaveAttribute('title', 'Mais zoom · 110%')

  wait(1200)
  expect(flash()).toBe('')

  fireEvent.keyDown(window, { key: '-', ctrlKey: true })
  expect(flash()).toBe('100%')
})

test.each(CONTENTS)('the floating buttons zoom every format: %s', async (format, content) => {
  renderWithProviders(<View document={doc('d1', format)} content={content} />)
  await wait(0)

  fireEvent.click(zoomIn())

  expect(zoomIn()).toHaveAttribute('title', 'Mais zoom · 110%')
  expect(screen.getAllByRole('button', { name: pt.document.stage.zoomOut })).toHaveLength(1)
  expect(button(pt.document.stage.enterFullscreen)).toBeInTheDocument()
})

test('they stay above the sheet tabs', () => {
  renderWithProviders(<View document={doc('d1', 'csv')} content={CONTENTS[3][1]} />)
  const stage = screen.getByRole('region', { name: pt.document.stage.label })

  expect(screen.getByRole('tablist')).toHaveAttribute('data-sheet-tabs')
  expect(screen.getByRole('tablist')).toHaveClass('h-(--sheet-tabs)')
  expect(stage).toHaveClass('has-data-sheet-tabs:[--stage-foot:var(--sheet-tabs)]')
  expect(stage).toContainElement(zoomIn())
})

test('they are not there in fullscreen', () => {
  renderWithProviders(<View {...TEXT} />)

  fireEvent.click(button(pt.document.stage.enterFullscreen))

  expect(screen.queryByRole('button', { name: pt.document.stage.zoomIn })).toBeNull()
  expect(screen.queryByRole('button', { name: pt.document.stage.zoomOut })).toBeNull()
  expect(screen.queryByRole('button', { name: pt.document.stage.enterFullscreen })).toBeNull()
})

// The reader (and its zoom) outlives the document, as in the Shell.
function TwoDocuments() {
  const reader = useReaderState()
  const [id, setId] = useState('d1')
  return (
    <>
      <button type="button" onClick={() => setId('d2')}>
        next document
      </button>
      <DocumentView document={doc(id, 'txt')} content={TEXT.content} reader={reader} actions={actions} />
    </>
  )
}

test('opening another document does not show the zoom', () => {
  renderWithProviders(<TwoDocuments />)
  fireEvent.click(zoomIn())

  fireEvent.click(button('next document'))

  expect(zoomIn()).toHaveAttribute('title', 'Mais zoom · 110%')
  expect(flash()).toBe('')
})

test('a button at the zoom limit keeps the focus and does nothing', () => {
  renderWithProviders(<View {...TEXT} />)
  zoomOut().focus()

  for (let step = 0; step < 6; step++) fireEvent.click(zoomOut())

  expect(zoomOut()).toHaveAttribute('aria-disabled', 'true')
  expect(zoomOut()).toHaveAttribute('title', 'Menos zoom · 50%')
  expect(zoomOut()).toHaveFocus()
})
