import { mockWindows } from '@tauri-apps/api/mocks'
import { fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import type { EpubReading } from '@/lib/bindings/EpubReading'
import type { ReadingPosition } from '@/lib/bindings/ReadingPosition'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { barStatus, waitForBar } from './barStatus'
import { ROOT, workspaceCommands } from './fixtures'

// Fixed-layout pages, the reading options and the touch and space turns of an
// EPUB (Design/specs/17-epub.md). jsdom has no layout: the stage is 800x600
// and a reflowable chapter is three columns wide.

const BOOK: Document = { ...ROOT.documents[0], id: 'd-epub', name: 'Livro.epub', format: 'epub' }
const viewOf = (document: Document) => ({ document, folders: [], derived: false, conversionTargets: [], position: null, width: null, height: null })
const COLUMN = 608
const GAP = 40
const REFLOWABLE = { layout: 'Reflowable' as const, width: null, height: null }
const FIXED = { layout: 'Fixed' as const, width: 600, height: 800 }
const chapterHtml = (n: number) => `<h1>Título ${n}</h1><p>Texto ${n}</p>`

const bookOf = (chapters: EpubBook['chapters'], position: ReadingPosition | null = null): EpubBook => ({ chapters, toc: [], position })
const reflowable = () => bookOf([REFLOWABLE, REFLOWABLE, REFLOWABLE])
const fixed = () => bookOf([FIXED, FIXED, FIXED])

const stage = { width: 800, height: 600 }
const pages = { count: 3 }
const resizes: (() => void)[] = []

function stubLayout() {
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockImplementation(() => stage.width)
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockImplementation(() => stage.height)
  vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockImplementation(() => pages.count * (COLUMN + GAP) - GAP)
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(() => ({ left: 0, top: 0, right: 800, bottom: 600, width: 800, height: 600, x: 0, y: 0, toJSON: () => ({}) }))
}

class FakeResizeObserver {
  constructor(callback: () => void) {
    resizes.push(callback)
  }
  observe() {}
  unobserve() {}
  disconnect() {}
}

type OsInternals = { __TAURI_OS_PLUGIN_INTERNALS__?: { platform: string } }

beforeEach(() => {
  Object.assign(stage, { width: 800, height: 600 })
  pages.count = 3
  resizes.length = 0
  stubLayout()
  vi.stubGlobal('ResizeObserver', FakeResizeObserver)
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
  delete (window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__
  Object.defineProperty(window, 'innerWidth', { configurable: true, value: 1024 })
})

type Setup = { book: EpubBook; reading?: Partial<EpubReading>; android?: boolean }

async function openBook({ book, reading = {}, android = false }: Setup) {
  if (android) {
    ;(window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__ = { platform: 'android' }
    Object.defineProperty(window, 'innerWidth', { configurable: true, value: 393 })
  }
  const calls = mockCommands(
    workspaceCommands({
      list_dir: () => ({ folders: [], documents: [BOOK] }),
      open_document: () => viewOf(BOOK),
      open_epub: () => book,
      epub_chapter: (args: unknown) => ({ html: chapterHtml((args as { chapter: number }).chapter), css: '' }),
      close_epub: () => null,
      save_position: () => null,
      set_epub_reading: () => null,
    }),
  )
  const prefs = { ...DEFAULT_PREFERENCES, epub_reading: { ...DEFAULT_PREFERENCES.epub_reading, ...reading } }
  const user = userEvent.setup()
  render(<App preferences={prefs} />)
  if (android) await user.click(await screen.findByRole('button', { name: pt.shell.openMenu }))
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: BOOK.name }))
  return { calls, user }
}

const host = () => document.querySelector('.epub-host') as HTMLElement
const shadow = () => host().shadowRoot as ShadowRoot
const content = () => shadow().querySelector('.folio-book') as HTMLElement
const sheet = () => shadow().querySelector('style')?.textContent ?? ''
const bookContent = () => shadow().querySelector('.folio-book') as HTMLElement
const stageElement = () => host().parentElement as HTMLElement
const pageElement = () => stageElement().parentElement as HTMLElement
// jsdom writes a zero offset away: `translate(175px) scale(0.75)` is x 175, y 0.
function placement() {
  const match = /translate\(([\d.]+)px(?:, ([\d.]+)px)?\) scale\(([\d.]+)\)/.exec(stageElement().style.transform)
  return match ? { x: Number(match[1]), y: Number(match[2] ?? 0), scale: Number(match[3]) } : null
}
const callsOf = <T extends { cmd: string }>(calls: T[], cmd: string) => calls.filter((call) => call.cmd === cmd)
const savedReadings = (calls: { cmd: string; args: unknown }[]) => callsOf(calls, 'set_epub_reading').map((call) => (call.args as { reading: EpubReading }).reading)
const toolbar = waitForBar
const reading = (patch: Partial<EpubReading>): EpubReading => ({ ...DEFAULT_PREFERENCES.epub_reading, ...patch })

async function openOptions(user: ReturnType<typeof userEvent.setup>) {
  await user.click(screen.getByRole('button', { name: pt.epub.reading.title }))
}

function resizeStage(width: number, height: number) {
  Object.assign(stage, { width, height })
  resizes.forEach((callback) => callback())
}

test('fixed_layout_page_is_scaled_to_fit_the_stage_and_follows_resize', async () => {
  await openBook({ book: fixed() })
  await toolbar('página 1 de 3 · 100%')

  expect(placement()).toEqual({ x: 175, y: 0, scale: 0.75 })
  expect(stageElement().style.transformOrigin).toMatch(/^0(px)? 0(px)?$/)
  expect(sheet()).toContain('width: 600px')
  expect(sheet()).toContain('height: 800px')
  expect(pageElement()).not.toHaveClass('shadow-page')

  resizeStage(400, 500)

  await vi.waitFor(() => expect(placement()).toEqual({ x: 12.5, y: 0, scale: 0.625 }))
})

test('fixed_layout_turns_page_by_chapter_and_toolbar_shows_page_n_of_t', async () => {
  const { user } = await openBook({ book: fixed() })
  expect(await toolbar('página 1 de 3 · 100%')).toBeInTheDocument()

  await user.keyboard('{ArrowRight}')
  expect(await toolbar('página 2 de 3 · 100%')).toBeInTheDocument()
  expect(content().querySelector('h1')).toHaveTextContent('Título 2')
  fireEvent.click(pageElement(), { clientX: 790 })
  expect(await toolbar('página 3 de 3 · 100%')).toBeInTheDocument()
  await user.keyboard('{PageUp}')
  expect(await toolbar('página 2 de 3 · 100%')).toBeInTheDocument()

  await user.click(screen.getByRole('button', { name: pt.document.stage.zoomIn }))
  expect(await toolbar('página 2 de 3 · 110%')).toBeInTheDocument()
  await vi.waitFor(() => expect(placement()).toEqual({ x: 152.5, y: 0, scale: 0.825 }))
})

test('mixed_book_toolbar_shows_chapter_n_of_t', async () => {
  const { user } = await openBook({ book: bookOf([REFLOWABLE, FIXED, REFLOWABLE]) })
  expect(await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()

  await user.keyboard('{ArrowRight}{ArrowRight}{ArrowRight}')

  expect(await toolbar('Capítulo 2 de 3 · 100%')).toBeInTheDocument()
  expect(sheet()).toContain('width: 600px')
})

test('reading_options_switch_flow_and_keep_the_position', async () => {
  pages.count = 4
  const { calls, user } = await openBook({ book: bookOf([REFLOWABLE, REFLOWABLE, REFLOWABLE], { kind: 'Chapter', chapter: 2, fraction: 0.5 }) })
  expect(await toolbar('Capítulo 2 de 3 · página 3 de 4 · 100%')).toBeInTheDocument()

  await openOptions(user)
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.scrolled }))
  expect(await toolbar('Capítulo 2 de 3 · 100%')).toBeInTheDocument()
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.paginated }))

  expect(await toolbar('Capítulo 2 de 3 · página 3 de 4 · 100%')).toBeInTheDocument()
  expect(savedReadings(calls).map(({ flow }) => flow)).toEqual(['scrolled', 'paginated'])
})

test('switching_from_a_turned_page_to_the_scrolled_flow_leaves_no_shift_in_the_text', async () => {
  pages.count = 4
  const { user } = await openBook({ book: bookOf([REFLOWABLE, REFLOWABLE, REFLOWABLE], { kind: 'Chapter', chapter: 2, fraction: 0.5 }) })
  await toolbar('Capítulo 2 de 3 · página 3 de 4 · 100%')
  expect(bookContent().style.transform).toContain('translateX(-')

  await openOptions(user)
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.scrolled }))
  await toolbar('Capítulo 2 de 3 · 100%')

  expect(bookContent().style.transform).toBe('')
})

test('custom_reading_controls_appear_only_with_personalize_and_save_through_set_epub_reading', async () => {
  const { calls, user } = await openBook({ book: reflowable() })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  await openOptions(user)
  expect(screen.queryByText(pt.epub.reading.size)).not.toBeInTheDocument()
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.custom }))
  expect(screen.getByText(pt.epub.reading.size)).toBeInTheDocument()
  expect(screen.getByText(pt.epub.reading.font)).toBeInTheDocument()
  expect(screen.getByText(pt.epub.reading.spacing)).toBeInTheDocument()
  expect(screen.getByText(pt.epub.reading.width)).toBeInTheDocument()
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.sans }))
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.relaxed }))
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.wide }))

  expect(savedReadings(calls).at(-1)).toEqual(reading({ style: 'custom', font_family: 'sans', line_height: 'relaxed', text_width: 'wide' }))
  expect(sheet()).toContain('line-height: 1.9 !important')
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.book }))
  expect(screen.queryByText(pt.epub.reading.size)).not.toBeInTheDocument()
})

test('size_steps_by_10_between_80_and_200', async () => {
  const { calls, user } = await openBook({ book: reflowable(), reading: { style: 'custom', font_size: 80 } })
  await vi.waitFor(() => expect(barStatus()).toMatch(/^Capítulo 1 de 3 · página 1 de \d · 100%$/)) // the column width follows the size
  await openOptions(user)
  const menu = within(screen.getByRole('menu'))
  const less = menu.getByRole('button', { name: pt.epub.reading.less })
  const more = menu.getByRole('button', { name: pt.epub.reading.more })
  expect(less).toBeDisabled()

  for (let step = 0; step < 12; step++) await user.click(more)

  expect(more).toBeDisabled()
  expect(savedReadings(calls).map((value) => value.font_size)).toEqual([90, 100, 110, 120, 130, 140, 150, 160, 170, 180, 190, 200])
  await user.click(less)
  expect(savedReadings(calls).at(-1)?.font_size).toBe(190)
})

test('fixed_layout_chapter_shows_the_options_do_not_apply_message', async () => {
  const { user } = await openBook({ book: fixed() })
  await toolbar('página 1 de 3 · 100%')

  await openOptions(user)

  expect(screen.getByText(pt.epub.reading.fixedLayout)).toBeInTheDocument()
  expect(within(screen.getByRole('menu')).queryByRole('radio')).not.toBeInTheDocument()
})

const touch = (x: number, y: number) => ({ clientX: x, clientY: y })

function swipe(from: number, to: number) {
  fireEvent.touchStart(pageElement(), { touches: [touch(from, 300)] })
  fireEvent.touchEnd(pageElement(), { touches: [], changedTouches: [touch(to, 310)] })
}

test('swipe_turns_the_page_on_android', async () => {
  await openBook({ book: reflowable(), android: true })
  expect(await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()

  swipe(300, 100)
  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
  swipe(100, 300)
  expect(await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')).toBeInTheDocument()
  fireEvent.touchStart(pageElement(), { touches: [touch(300, 300)] })
  fireEvent.touchEnd(pageElement(), { touches: [], changedTouches: [touch(280, 300)] })
  expect(barStatus()).toBe('Capítulo 1 de 3 · página 1 de 3 · 100%')
})

test('swipe_turns_a_fixed_layout_page_on_android', async () => {
  await openBook({ book: fixed(), android: true })
  await toolbar('página 1 de 3 · 100%')

  swipe(300, 100)

  expect(await toolbar('página 2 de 3 · 100%')).toBeInTheDocument()
})

test('swipe_does_nothing_on_desktop', async () => {
  await openBook({ book: reflowable() })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  swipe(300, 100)

  expect(barStatus()).toBe('Capítulo 1 de 3 · página 1 de 3 · 100%')
})

test('space_turns_to_the_next_page', async () => {
  const { user } = await openBook({ book: reflowable() })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')

  await user.keyboard(' ')

  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
})

test('shift_space_turns_to_the_previous_page', async () => {
  const { user } = await openBook({ book: reflowable() })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  await user.keyboard('{ArrowRight}{ArrowRight}')
  await toolbar('Capítulo 1 de 3 · página 3 de 3 · 100%')

  await user.keyboard('{Shift>} {/Shift}')

  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
})

test('space_in_a_fixed_layout_book_opens_the_next_page', async () => {
  const { user } = await openBook({ book: fixed() })
  await toolbar('página 1 de 3 · 100%')

  await user.keyboard(' ')

  expect(await toolbar('página 2 de 3 · 100%')).toBeInTheDocument()
})

test('arrow_keys_inside_the_options_menu_do_not_turn_the_page', async () => {
  const { user } = await openBook({ book: reflowable() })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  await openOptions(user)

  await user.keyboard('{ArrowRight}')

  expect(barStatus()).toBe('Capítulo 1 de 3 · página 1 de 3 · 100%')
})

test('use_book_style_drops_the_custom_rules_and_saves_the_choice', async () => {
  const { calls, user } = await openBook({ book: reflowable(), reading: { style: 'custom', line_height: 'relaxed' } })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  expect(sheet()).toContain('line-height: 1.9 !important')

  await openOptions(user)
  await user.click(screen.getByRole('radio', { name: pt.epub.reading.book }))

  expect(sheet()).not.toContain('line-height: 1.9 !important')
  expect(savedReadings(calls).at(-1)?.style).toBe('book')
})

test('toc_marks_the_current_chapter_and_follows_the_reading', async () => {
  const labels = ['Parte I', 'Meio', 'Final']
  const toc = labels.map((label, index) => ({ label, chapter: index + 1, anchor: null, children: [] }))
  const { user } = await openBook({ book: { ...bookOf([REFLOWABLE, REFLOWABLE, REFLOWABLE]), toc } })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  const marked = () => screen.getAllByRole('menuitem').filter((item) => item.className.includes('border-nav-accent')).map((item) => item.textContent)

  await user.click(screen.getByRole('button', { name: pt.epub.toc }))
  expect(marked()).toEqual(['Parte I'])
  await user.click(screen.getByRole('menuitem', { name: 'Final' }))
  await toolbar('Capítulo 3 de 3 · página 1 de 3 · 100%')
  await user.click(screen.getByRole('button', { name: pt.epub.toc }))

  expect(marked()).toEqual(['Final'])
})

test('the next page key at the end of the text goes to the next chapter at once', async () => {
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) {
    return this.hasAttribute('data-stage-end') ? 178 : 0
  })
  const { user } = await openBook({ book: reflowable(), reading: { flow: 'scrolled' } })
  await toolbar('Capítulo 1 de 3 · 100%')
  // 2000px of text, then the room of the floating buttons.
  Object.defineProperty(stageElement(), 'scrollHeight', { configurable: true, value: 2178 })
  stageElement().scrollTop = 2000 - stage.height

  await user.keyboard('{PageDown}')

  expect(await toolbar('Capítulo 2 de 3 · 100%')).toBeInTheDocument()
})

test('a zoom at the end of a chapter keeps the last lines above the buttons', async () => {
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) {
    return this.hasAttribute('data-stage-end') ? 178 : 0
  })
  const { user } = await openBook({ book: reflowable(), reading: { flow: 'scrolled' } })
  await toolbar('Capítulo 1 de 3 · 100%')
  Object.defineProperty(stageElement(), 'scrollHeight', { configurable: true, value: 2178 })
  // The last line at the bottom of the stage, behind the buttons' corner.
  stageElement().scrollTop = 2000 - stage.height
  fireEvent.scroll(stageElement())

  await user.click(screen.getByRole('button', { name: pt.document.stage.zoomIn }))
  await toolbar('Capítulo 1 de 3 · 110%')

  expect(stageElement().scrollTop).toBe(2178 - stage.height)
})

test('a short chapter entered in scrolled flow is saved', async () => {
  const { calls, user } = await openBook({ book: reflowable(), reading: { flow: 'scrolled' } })
  await toolbar('Capítulo 1 de 3 · 100%')
  await user.keyboard('{PageDown}')
  await toolbar('Capítulo 2 de 3 · 100%')
  // 500px of text: only the room of the buttons would scroll.
  Object.defineProperty(stageElement(), 'scrollHeight', { configurable: true, value: 678 })
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) {
    return this.hasAttribute('data-stage-end') ? 178 : 0
  })

  fireEvent.scroll(stageElement())
  fireEvent(window, new Event('pagehide'))

  await vi.waitFor(() => expect(callsOf(calls, 'save_position').at(-1)?.args).toMatchObject({ position: { kind: 'Chapter', chapter: 2, fraction: 0 } }))
})

test('in fullscreen a click on the book hides the header and still turns the page', async () => {
  mockWindows('main')
  const { user } = await openBook({ book: reflowable() })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  await user.keyboard('{F11}')
  fireEvent.click(screen.getByTestId('top-strip'))

  fireEvent.click(pageElement(), { clientX: 780 })

  expect(screen.getByTestId('header-bar')).toHaveAttribute('inert')
  await user.keyboard('{F11}')
  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
})

test('after leaving fullscreen with Esc, space turns the page of the book', async () => {
  mockWindows('main')
  const { user } = await openBook({ book: reflowable() })
  await toolbar('Capítulo 1 de 3 · página 1 de 3 · 100%')
  const stage = screen.getByRole('region', { name: pt.document.stage.label })
  await user.keyboard('{F11}')
  await vi.waitFor(() => expect(stage).toHaveFocus())

  await user.keyboard('{Escape}')
  await new Promise((resolve) => setTimeout(resolve, 100)) // the focus settles two frames later
  await user.keyboard(' ')

  expect(await toolbar('Capítulo 1 de 3 · página 2 de 3 · 100%')).toBeInTheDocument()
})
