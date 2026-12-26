import { act, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import type { PageMove } from '@/features/document/pageScroll'
import type { ReaderState } from '@/features/document/useReaderState'
import { EpubDisplay } from '@/features/epub/EpubDisplay'
import { usePreferences } from '@/features/preferences/preferences-context'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import type { ReadingPosition } from '@/lib/bindings/ReadingPosition'
import { mockCommands, renderWithProviders, stubStage } from '@/test-utils'

// The open EPUB book when the chosen fonts change, when its chapter is still
// loading and when its text is recomposed. jsdom has no layout: the stage is
// 800x600 and a chapter is `pages.count` columns wide.
const STAGE = { width: 800, height: 600 }
const COLUMN = 608
const GAP = 40
const info = { layout: 'Reflowable' as const, width: null, height: null }
const pages = { count: 3 }
const chapterHtml = (n: number) => `<h1>Título ${n}</h1><p>Texto ${n}</p>`
const bookOf = (position: ReadingPosition): EpubBook => ({ chapters: [info, info, info], toc: [], position })
const content = () => document.querySelector('.epub-host')?.shadowRoot?.querySelector('.folio-book') as HTMLElement
const callsOf = (calls: { cmd: string }[], cmd: string) => calls.filter((call) => call.cmd === cmd)

beforeEach(() => {
  pages.count = 3
  stubStage(STAGE)
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(STAGE.width)
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(STAGE.height)
  vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockImplementation(() => pages.count * (COLUMN + GAP) - GAP)
})

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
  document.documentElement.removeAttribute('style')
  Reflect.deleteProperty(document, 'fonts')
})

// The app has no font picker yet: the change is made through the preferences.
function ReadingFontChange() {
  const { setReadingFont } = usePreferences()
  return <button onClick={() => setReadingFont('Noto Serif')}>Noto Serif</button>
}

test('changing the reading font keeps the place in the open book', async () => {
  pages.count = 4
  const chapter = { html: chapterHtml(1), css: '' }
  const calls = mockCommands({ epub_chapter: () => chapter, set_reading_font: () => null, close_epub: () => null })
  const reader = { zoom: 100, fullscreen: true } as ReaderState
  const reading = { start: null, onPosition: () => {}, pageRef: { current: null }, pagerRef: { current: null } }
  const book = bookOf({ kind: 'Chapter', chapter: 1, fraction: 0.5 })
  const user = userEvent.setup()
  renderWithProviders(
    <>
      <EpubDisplay id="d-epub" book={book} reader={reader} reading={reading} onLink={() => {}} />
      <ReadingFontChange />
    </>,
  )
  await waitFor(() => expect(content()?.style.transform).toBe(`translateX(-${2 * (COLUMN + GAP)}px)`))

  // The new font takes more pages: half of the chapter is now the fifth one.
  pages.count = 8
  await user.click(screen.getByRole('button', { name: 'Noto Serif' }))

  expect(content().style.transform).toBe(`translateX(-${4 * (COLUMN + GAP)}px)`)
  expect(document.documentElement.style.getPropertyValue('--font-reading')).toBe('"Noto Serif"')
  expect(callsOf(calls, 'set_reading_font')).toEqual([{ cmd: 'set_reading_font', args: { name: 'Noto Serif' } }])
})

// The reader alone, so a test can change the font or leave while it is open.
function renderReader(position: ReadingPosition) {
  const reader = { zoom: 100, fullscreen: true } as ReaderState
  const reading = { start: null, onPosition: vi.fn(), pageRef: { current: null }, pagerRef: { current: null as null | ((move: PageMove) => void) } }
  const view = renderWithProviders(
    <>
      <EpubDisplay id="d-epub" book={bookOf(position)} reader={reader} reading={reading} onLink={() => {}} />
      <ReadingFontChange />
    </>,
  )
  return { ...view, reading }
}

// Lets the promises that are already settled run their callbacks.
const settle = () => act(() => new Promise<void>((done) => setTimeout(done, 0)))

test('leaving the book before the fonts load reports no position', async () => {
  let loaded: () => void = () => {}
  const ready = new Promise<void>((done) => (loaded = done))
  Object.defineProperty(document, 'fonts', { configurable: true, value: { ready, addEventListener() {}, removeEventListener() {} } })
  mockCommands({ epub_chapter: () => ({ html: chapterHtml(2), css: '' }), close_epub: () => null })
  const { reading, unmount } = renderReader({ kind: 'Chapter', chapter: 2, fraction: 0.5 })
  await waitFor(() => expect(content()).not.toBeNull())
  unmount()
  reading.onPosition.mockClear()

  loaded()
  await settle()

  expect(reading.onPosition).not.toHaveBeenCalled()
})

test('a font changed while the previous chapter loads still opens its last page', async () => {
  let arrive: (chapter: unknown) => void = () => {}
  const slow = new Promise((done) => (arrive = done))
  mockCommands({ epub_chapter: (args) => ((args as { chapter: number }).chapter === 1 ? slow : { html: chapterHtml(2), css: '' }), set_reading_font: () => null })
  const { reading } = renderReader({ kind: 'Chapter', chapter: 2, fraction: 0 })
  await waitFor(() => expect(content()).not.toBeNull())
  const user = userEvent.setup()

  act(() => reading.pagerRef.current?.('previous'))
  await user.click(screen.getByRole('button', { name: 'Noto Serif' }))
  // The previous chapter is longer: its last page is the sixth.
  pages.count = 6
  arrive({ html: chapterHtml(1), css: '' })
  await settle()

  expect(content().style.transform).toBe(`translateX(-${5 * (COLUMN + GAP)}px)`)
})

test('a page turned while the previous chapter loads does not move its target', async () => {
  let arrive: (chapter: unknown) => void = () => {}
  const slow = new Promise((done) => (arrive = done))
  mockCommands({ epub_chapter: (args) => ((args as { chapter: number }).chapter === 1 ? slow : { html: chapterHtml(2), css: '' }) })
  const { reading } = renderReader({ kind: 'Chapter', chapter: 2, fraction: 0 })
  await waitFor(() => expect(content()).not.toBeNull())

  act(() => reading.pagerRef.current?.('previous'))
  act(() => reading.pagerRef.current?.('next'))
  pages.count = 6
  arrive({ html: chapterHtml(1), css: '' })
  await settle()

  expect(content().style.transform).toBe(`translateX(-${5 * (COLUMN + GAP)}px)`)
})

test('pressing previous twice at a chapter edge opens the previous chapter', async () => {
  let arrive: (chapter: unknown) => void = () => {}
  const slow = new Promise((done) => (arrive = done))
  const calls = mockCommands({ epub_chapter: (args) => ((args as { chapter: number }).chapter === 2 ? slow : { html: chapterHtml((args as { chapter: number }).chapter), css: '' }) })
  const { reading } = renderReader({ kind: 'Chapter', chapter: 3, fraction: 0 })
  await waitFor(() => expect(content()).not.toBeNull())

  act(() => reading.pagerRef.current?.('previous'))
  act(() => reading.pagerRef.current?.('previous'))
  arrive({ html: chapterHtml(2), css: '' })
  await settle()

  expect(callsOf(calls, 'epub_chapter').map((call) => (call as { args?: unknown }).args)).toMatchObject([{ chapter: 3 }, { chapter: 2 }])
  expect(content().querySelector('h1')?.textContent).toBe('Título 2')
})

test('the chapter on screen stays aligned while the next one loads', async () => {
  const stage = stubStage(STAGE)
  pages.count = 4
  let arrive: (chapter: unknown) => void = () => {}
  const slow = new Promise((done) => (arrive = done))
  mockCommands({ epub_chapter: (args) => ((args as { chapter: number }).chapter === 3 ? slow : { html: chapterHtml(2), css: '' }) })
  const { reading } = renderReader({ kind: 'Chapter', chapter: 2, fraction: 0.75 })
  await waitFor(() => expect(content()?.style.transform).toBe(`translateX(-${3 * (COLUMN + GAP)}px)`))
  act(() => reading.pagerRef.current?.('next'))
  reading.onPosition.mockClear()

  // A window half as wide: the column shrinks to 352px (400 less 24 on each side).
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(400)
  act(() => stage.resize({ width: 400, height: STAGE.height }))

  expect(content().style.transform).toBe(`translateX(-${3 * (352 + GAP)}px)`)
  expect(reading.onPosition).not.toHaveBeenCalled()
  arrive({ html: chapterHtml(3), css: '' })
  await settle()
  expect(content().style.transform).toBe('translateX(0px)')
})

test('a font that arrives late keeps the page of the open book', async () => {
  // Nothing is loading when the book opens; the chosen font is, and takes its time.
  let ready = Promise.resolve()
  let arrive: () => void = () => {}
  const fonts = { get ready() { return ready }, addEventListener() {}, removeEventListener() {} }
  Object.defineProperty(document, 'fonts', { configurable: true, value: fonts })
  pages.count = 4
  mockCommands({ epub_chapter: () => ({ html: chapterHtml(2), css: '' }), set_reading_font: () => null })
  renderReader({ kind: 'Chapter', chapter: 2, fraction: 0.5 })
  await waitFor(() => expect(content()?.style.transform).toBe(`translateX(-${2 * (COLUMN + GAP)}px)`))

  // The generic font, shown meanwhile, takes three pages; the chosen one, four.
  ready = new Promise<void>((done) => (arrive = done))
  pages.count = 3
  await userEvent.setup().click(screen.getByRole('button', { name: 'Noto Serif' }))
  pages.count = 4
  arrive()
  await settle()

  expect(content().style.transform).toBe(`translateX(-${2 * (COLUMN + GAP)}px)`)
})

// Goes back from the first page of the second chapter: the first one, six pages
// long, opens on its last.
async function enterFromTheEnd() {
  mockCommands({ epub_chapter: (args) => ({ html: chapterHtml((args as { chapter: number }).chapter), css: '' }), set_reading_font: () => null })
  const { reading } = renderReader({ kind: 'Chapter', chapter: 2, fraction: 0 })
  await waitFor(() => expect(content()).not.toBeNull())
  pages.count = 6
  act(() => reading.pagerRef.current?.('previous'))
  await waitFor(() => expect(content().style.transform).toBe(`translateX(-${5 * (COLUMN + GAP)}px)`))
}

test('a chapter entered from its end keeps its page when the text grows', async () => {
  await enterFromTheEnd()

  // The sixth page of six starts where the eleventh of twelve does.
  pages.count = 12
  await userEvent.setup().click(screen.getByRole('button', { name: 'Noto Serif' }))

  expect(content().style.transform).toBe(`translateX(-${10 * (COLUMN + GAP)}px)`)
})

test('a chapter entered from its end stays there while its images arrive', async () => {
  await enterFromTheEnd()

  pages.count = 8
  act(() => void content().querySelector('h1')?.dispatchEvent(new Event('load')))

  expect(content().style.transform).toBe(`translateX(-${7 * (COLUMN + GAP)}px)`)
})
