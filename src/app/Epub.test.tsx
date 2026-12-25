import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { Preferences } from '@/lib/bindings/Preferences'
import type { ReadingPosition } from '@/lib/bindings/ReadingPosition'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// A reflowable EPUB in the stage (Design/specs/17-epub.md). jsdom has no
// layout: the stage is 800x600, a chapter is `pages.count` columns wide, and
// the anchor `sec3` sits on the third page.

const BOOK: Document = { ...ROOT.documents[0], id: 'd-epub', name: 'Livro.epub', format: 'epub' }
const viewOf = (document: Document) => ({ document, folders: [], derived: false, conversionTargets: [], position: null, width: null, height: null })
const STAGE = { width: 800, height: 600 }
const COLUMN = 608
const GAP = 40
const info = { layout: 'Reflowable' as const, width: null, height: null }
const entry = (label: string, chapter: number | null, anchor: string | null = null, children: EpubBook['toc'] = []) => ({ label, chapter, anchor, children })
const TOC = [entry('Parte I', 1, null, [entry('Seção 1', 2, 'sec3')]), entry('Sem destino', null), entry('Final', 3)]

const pages = { count: 3 }
const chapterHtml = (n: number) =>
  `<h1>Título ${n}</h1><p id="sec${n}">Texto ${n} <a href="folio-epub:3#fim">adiante</a> <a href="https://example.org">site</a></p><p id="sec3">Âncora</p><p id="fim">Fim</p>`

function bookOf(position: ReadingPosition | null = null): EpubBook {
  return { chapters: [info, info, info], toc: TOC, position }
}

function stubLayout() {
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(STAGE.width)
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(STAGE.height)
  vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockImplementation(() => pages.count * (COLUMN + GAP) - GAP)
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    const left = this.id === 'sec3' ? 2 * (COLUMN + GAP) + 10 : 0
    return { left, right: left + STAGE.width, top: 0, bottom: STAGE.height, width: STAGE.width, height: STAGE.height, x: left, y: 0, toJSON: () => ({}) }
  })
}

beforeEach(() => {
  pages.count = 3
  stubLayout()
  vi.spyOn(console, "warn").mockImplementation(() => {})
})

afterEach(() => {
  vi.restoreAllMocks()
  delete document.documentElement.dataset.theme
})

type Setup = { book?: EpubBook; open?: () => unknown; chapter?: (n: number) => unknown; preferences?: Partial<Preferences>; reading?: Partial<EpubReading> }

async function openBook({ book = bookOf(), open, chapter, preferences = {}, reading = {} }: Setup = {}) {
  const calls = mockCommands(
    workspaceCommands({
      list_dir: () => ({ folders: [], documents: [BOOK] }),
      open_document: () => viewOf(BOOK),
      open_epub: open ?? (() => book),
      epub_chapter: (args: unknown) => {
        const { chapter: n } = args as { chapter: number }
        return chapter ? chapter(n) : { html: chapterHtml(n), css: 'h1{color:red}' }
      },
      close_epub: () => null,
      save_position: () => null,
      follow_link: () => ({ kind: 'External', url: 'https://example.org' }),
      open_external_link: () => null,
      show_document_in_folder: () => null,
    }),
  )
  const prefs = { ...DEFAULT_PREFERENCES, ...preferences, epub_reading: { ...DEFAULT_PREFERENCES.epub_reading, ...reading } }
  const user = userEvent.setup()
  render(<App preferences={prefs} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: BOOK.name }))
  return { calls, user }
}

const host = () => document.querySelector('.epub-host') as HTMLElement
const shadow = () => host().shadowRoot as ShadowRoot
const content = () => shadow().querySelector('.folio-book') as HTMLElement
const sheet = () => shadow().querySelector('style')?.textContent ?? ''
const pageElement = () => host().parentElement?.parentElement as HTMLElement
const callsOf = (calls: { cmd: string }[], cmd: string) => calls.filter((call) => call.cmd === cmd)
const toolbar = (text: string) => screen.findByText(text)

test('epub opens in the epub reader', async () => {
  const { calls } = await openBook()

  expect(await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()
  expect(callsOf(calls, 'open_epub')).toContainEqual({ cmd: 'open_epub', args: { id: 'd-epub' } })
  expect(content().querySelector('h1')).toHaveTextContent('Título 1')
})

test('opens at the saved chapter and fraction', async () => {
  pages.count = 4
  const { calls } = await openBook({ book: bookOf({ kind: 'Chapter', chapter: 2, fraction: 0.5 }) })

  expect(await toolbar('Capítulo 2 de 3 · página 3 de 4 · 100%')).toBeInTheDocument()
  expect(callsOf(calls, 'epub_chapter')).toEqual([{ cmd: 'epub_chapter', args: { id: 'd-epub', chapter: 2 } }])
})

test('a chapter that no longer exists opens the last one', async () => {
  await openBook({ book: bookOf({ kind: 'Chapter', chapter: 9, fraction: 0 }) })

  expect(await toolbar('Capítulo 3 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()
})

test('pagination counts pages and turns with keys and edge clicks', async () => {
  const { user } = await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  expect(content().style.transform).toBe('translateX(0px)')

  await user.keyboard('{ArrowRight}')
  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
  expect(content().style.transform).toBe(`translateX(-${COLUMN + GAP}px)`)
  await user.keyboard('{PageDown}')
  expect(await toolbar('Capítulo 1 de 3 · página 3 de 3 · 100%')).toBeInTheDocument()
  fireEvent.click(pageElement(), { clientX: 10 })
  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
  fireEvent.click(pageElement(), { clientX: 400 })
  expect(screen.getByText('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
  fireEvent.click(pageElement(), { clientX: 790 })
  expect(await toolbar('Capítulo 1 de 3 · página 3 de 3 · 100%')).toBeInTheDocument()
})

test('turning past the last page loads the next chapter and back goes to the previous last page', async () => {
  const { user } = await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  await user.keyboard('{ArrowRight}{ArrowRight}{ArrowRight}')
  expect(await toolbar('Capítulo 2 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()
  expect(content().querySelector('h1')).toHaveTextContent('Título 2')
  await user.keyboard('{ArrowLeft}')
  expect(await toolbar('Capítulo 1 de 3 · página 3 de 3 · 100%')).toBeInTheDocument()
  expect(content().querySelector('h1')).toHaveTextContent('Título 1')
})

test('scroll flow shows one chapter with previous and next buttons', async () => {
  const { user } = await openBook({ reading: { flow: 'scrolled' } })

  expect(await toolbar('Capítulo 1 de 3 · 100%')).toBeInTheDocument()
  expect(screen.queryByRole('button', { name: pt.epub.previousChapter })).not.toBeInTheDocument()
  expect(screen.getByText('Seção 1')).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.epub.nextChapter }))
  expect(await toolbar('Capítulo 2 de 3 · 100%')).toBeInTheDocument()
  expect(content().querySelector('h1')).toHaveTextContent('Título 2')
  await user.click(screen.getByRole('button', { name: pt.epub.previousChapter }))
  expect(await toolbar('Capítulo 1 de 3 · 100%')).toBeInTheDocument()
})

test('toolbar text shows chapter, page and zoom', async () => {
  const { user } = await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  await user.click(screen.getByRole('button', { name: pt.document.stage.zoomIn }))

  expect(await toolbar('Capítulo 1 de 3 · página 1 de 3 · 110%')).toBeInTheDocument()
  expect(sheet()).toContain('font-size: 17.6px')
})

test('toc lists nested entries and navigates to chapter and anchor', async () => {
  const { user } = await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  await user.click(screen.getByRole('button', { name: pt.epub.toc }))
  expect(screen.getAllByRole('menuitem').map((item) => item.textContent)).toEqual(['Parte I', 'Seção 1', 'Final'])
  expect(screen.getByText('Sem destino')).not.toHaveAttribute('role', 'menuitem')
  await user.click(screen.getByRole('menuitem', { name: 'Seção 1' }))

  expect(await toolbar('Capítulo 2 de 3 · página 3 de 3 · 100%')).toBeInTheDocument()
})

test('folio-epub link navigates and external link asks first', async () => {
  const { calls, user } = await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  await user.click(shadow().querySelector('a[href="https://example.org"]') as HTMLElement)
  await waitFor(() => expect(callsOf(calls, 'open_external_link')).toHaveLength(1))
  expect(callsOf(calls, 'open_external_link')[0]).toEqual({ cmd: 'open_external_link', args: expect.objectContaining({ id: 'd-epub', href: 'https://example.org' }) })
  await user.click(shadow().querySelector('a[href^="folio-epub"]') as HTMLElement)

  expect(await toolbar('Capítulo 3 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()
})

test('position is saved as chapter and fraction', async () => {
  const { calls, user } = await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  await user.keyboard('{ArrowRight}')
  await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')
  window.dispatchEvent(new Event('pagehide'))

  const position = { kind: 'Chapter', chapter: 1, fraction: 1 / 3 }
  await waitFor(() => expect(callsOf(calls, 'save_position')).toContainEqual({ cmd: 'save_position', args: { id: 'd-epub', position } }))
})

test('drm book shows the drm state with show in folder', async () => {
  const { calls, user } = await openBook({
    open: () => {
      throw { kind: 'DrmProtected', id: 'd-epub' }
    },
  })

  expect(await screen.findByText(pt.epub.drm)).toBeInTheDocument()
  expect(screen.queryByRole('button', { name: pt.epub.toc })).not.toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.document.showInFolder }))
  expect(callsOf(calls, 'show_document_in_folder')).toHaveLength(1)
})

test('broken chapter shows its failure and others still open', async () => {
  const { user } = await openBook({
    book: bookOf({ kind: 'Chapter', chapter: 2, fraction: 0 }),
    chapter: (n) => {
      if (n === 2) throw { kind: 'ReadFailed', id: 'd-epub' }
      return { html: chapterHtml(n), css: '' }
    },
  })

  expect(await screen.findByText(pt.epub.chapterFailed)).toBeInTheDocument()
  expect(screen.getByRole('button', { name: pt.document.stage.retry })).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.epub.nextChapter }))
  expect(await toolbar('Capítulo 3 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()
  expect(screen.queryByText(pt.epub.chapterFailed)).not.toBeInTheDocument()
})

test('dark theme injects the override sheet and light keeps book colors', async () => {
  await openBook({ preferences: { theme: 'dark' } })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  expect(sheet()).toContain('color: var(--tx-2) !important')
  expect(sheet()).toContain('color: var(--accent) !important')
  expect(sheet()).toContain('border-color: var(--line-6) !important')
  expect(sheet().indexOf('h1{color:red}')).toBeLessThan(sheet().indexOf('var(--tx-2)'))
  expect(pageElement()).toHaveClass('bg-surf-2')
})

test('light theme keeps the colors of the book', async () => {
  await openBook({ preferences: { theme: 'light' } })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  expect(sheet()).toContain('h1{color:red}')
  expect(sheet()).not.toContain('transparent')
  expect(sheet()).toContain('color: var(--paper-tx)')
  expect(pageElement()).toHaveClass('bg-paper')
})

test('custom reading applies size, family, line height and width', async () => {
  await openBook({ reading: { style: 'custom', font_size: 125, font_family: 'sans', line_height: 'relaxed', text_width: 'narrow' } })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  expect(sheet()).toContain('font-size: 20px')
  expect(sheet()).toContain('font-family: var(--font-sans) !important')
  expect(sheet()).toContain('line-height: 1.9 !important')
  expect(sheet()).toContain('width: 600px')
})

test('book css and html go inside the shadow root', async () => {
  await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  expect(shadow().querySelectorAll('style')).toHaveLength(1)
  expect(sheet()).toContain('h1{color:red}')
  expect(screen.queryByText('Título 1')).toBeNull()
  expect(Array.from(document.querySelectorAll('style')).some((style) => style.textContent?.includes('h1{color:red}'))).toBe(false)
  expect(getComputedStyle(host()).display).toBe('block')
})

// A collapsed text in the chapter, as any EPUB may carry.
function addDetails(): HTMLElement {
  content().insertAdjacentHTML('beforeend', '<details><summary>Texto da imagem</summary><p>linha 1</p></details><img alt="">')
  return content().querySelector('details') as HTMLElement
}

function toggle(details: HTMLElement, open: boolean, count: number) {
  pages.count = count
  details.toggleAttribute('open', open)
  fireEvent(details, new Event('toggle'))
}

test('opening and closing a collapsed text repaginates without leaving the page', async () => {
  const { user } = await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  await user.keyboard('{ArrowRight}')
  const details = addDetails()

  toggle(details, true, 5)
  expect(await toolbar('Capítulo 1 de 3 · página 2 de 5 · 100%')).toBeInTheDocument()
  expect(content().style.transform).toBe(`translateX(-${COLUMN + GAP}px)`)
  toggle(details, false, 3)
  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
})

test('opening a collapsed text in the scrolled flow does not move the scroll', async () => {
  const height = vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockReturnValue(1600)
  await openBook({ reading: { flow: 'scrolled' } })
  await toolbar('Capítulo 1 de 3 · 100%')
  const details = addDetails()
  const scroller = host().parentElement as HTMLElement
  scroller.scrollTop = 500
  fireEvent.scroll(scroller)

  height.mockReturnValue(3000)
  toggle(details, true, 3)
  fireEvent.load(content().querySelector('img') as HTMLElement) // lays the chapter out again

  expect(scroller.scrollTop).toBe(500)
})

test('a click on a summary at the edge of the page does not turn it', async () => {
  await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  const summary = addDetails().querySelector('summary') as HTMLElement

  fireEvent.click(summary, { clientX: 790 })

  expect(screen.getByText('Capítulo 1 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()
})

test('a click beside the summary still turns the page', async () => {
  await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  const text = addDetails().querySelector('p') as HTMLElement

  fireEvent.click(text, { clientX: 790 })

  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
})

test('space and shift space on a focused summary do not turn the page', async () => {
  const { user } = await openBook()
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  await user.keyboard('{ArrowRight}')
  await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')
  const summary = addDetails().querySelector('summary') as HTMLElement
  summary.focus()

  const space = fireEvent.keyDown(summary, { key: ' ' })
  const shiftSpace = fireEvent.keyDown(summary, { key: ' ', shiftKey: true })

  expect([space, shiftSpace]).toEqual([true, true]) // neither was taken from the summary
  expect(screen.getByText('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
})

test('a book image fits the page without being stretched', async () => {
  await openBook()

  await waitFor(() => expect(sheet()).toMatch(/\.folio-book img[^{}]*\{[^}]*object-fit: contain;/))
})
