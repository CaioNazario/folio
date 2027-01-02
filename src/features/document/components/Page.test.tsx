import { act, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { applyFonts, dropMissingFonts, fontsInUse } from '@/features/preferences/fonts'
import { mockCommands, stubStage } from '@/test-utils'
import { Page } from './Page'

// jsdom has no layout: the text is `height.text` tall in a 200px page, and
// `reflow.tall` once the fonts differ from the ones `reflow` was asked in.
const height = { text: 1200 }
let reflow: { from: string; tall: number } | null = null
const reflowOnFontChange = (tall: number) => (reflow = { from: fontsInUse(), tall })

beforeEach(() => {
  height.text = 1200
  reflow = null
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(200)
  vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockImplementation(() => (reflow && fontsInUse() !== reflow.from ? reflow.tall : height.text))
})

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
  document.documentElement.removeAttribute('style')
})

test('changing the reading font keeps the place in a text document', () => {
  render(<Page zoom={100}>Notas</Page>)
  const page = screen.getByRole('article')
  page.scrollTop = 250
  fireEvent.scroll(page)

  reflowOnFontChange(2200)
  act(() => applyFonts({ reading_font: 'Wide Serif' }))

  expect(page.scrollTop).toBe(500)
})

test('a missing font dropped after opening keeps the saved place', async () => {
  mockCommands({ list_fonts: () => ['Noto Serif'] })
  applyFonts({ reading_font: 'Gone Serif' })
  render(
    <Page zoom={100} initialScroll={0.5}>
      Notas
    </Page>,
  )

  reflowOnFontChange(2200)
  await act(() => dropMissingFonts({ interface_font: null, reading_font: 'Gone Serif' }))

  expect(screen.getByRole('article').scrollTop).toBe(1000)
})

// A page scrolled to a quarter of a 1200px text.
function scrolledPage(zoom: number) {
  const view = render(<Page zoom={zoom}>Notas</Page>)
  const page = screen.getByRole('article')
  page.scrollTop = 250
  fireEvent.scroll(page)
  return { ...view, page }
}

// The same pixel is an eighth of the text once it is 2200px tall.
test('changing the font after a zoom keeps the text on screen', () => {
  const { page, rerender } = scrolledPage(100)
  height.text = 2200
  rerender(<Page zoom={150}>Notas</Page>)

  reflowOnFontChange(3200)
  act(() => applyFonts({ reading_font: 'Wide Serif' }))

  expect(page.scrollTop).toBe(375)
})

test('changing the font after a resize keeps the text on screen', () => {
  const stage = stubStage({ width: 800, height: 200 })
  const { page } = scrolledPage(100)
  height.text = 2200
  act(() => stage.resize({ width: 400, height: 200 }))

  reflowOnFontChange(3200)
  act(() => applyFonts({ reading_font: 'Wide Serif' }))

  expect(page.scrollTop).toBe(375)
})

test('an image that loads late does not move the text when the font changes', () => {
  const { page } = scrolledPage(100)
  // The image makes the text taller without scrolling it.
  height.text = 2200

  reflowOnFontChange(3200)
  act(() => applyFonts({ reading_font: 'Wide Serif' }))

  expect(page.scrollTop).toBe(375)
})

// jsdom applies no CSS: what can be checked is what each size is written with.
test('zoom scales the width, the text and the margins of the sheet', () => {
  render(<Page zoom={150}>Notas</Page>)
  const page = screen.getByRole('article')
  const sizes = page.firstElementChild!.className.split(' ').filter((name) => /(^|:)(max-w|min-h|text|px|py)-\[/.test(name))

  expect(page.style.getPropertyValue('--zoom')).toBe('1.5')
  for (const size of ['max-w-', 'min-h-', 'text-', 'px-', 'py-']) expect(sizes.some((name) => name.startsWith(size))).toBe(true)
  expect(sizes.filter((name) => !name.includes('var(--zoom)'))).toEqual([])
})

test('the reading area scrolls, not the sheet', () => {
  render(<Page zoom={100}>Notas</Page>)
  const page = screen.getByRole('article')

  expect(page.className).toContain('overflow-y-auto')
  expect(page.firstElementChild).toHaveTextContent('Notas')
  expect(page.firstElementChild!.className).not.toMatch(/overflow|(^| )h-/)
})

// A stage of 840px. The only layout simulated is what moves the scroll: the
// room above the sheet (26px), its minimum height, as its class writes it, and
// the room of the buttons.
const STAGE = { view: 840, top: 26, reference: 940, room: 122 }

function stageOf(text: number) {
  const minHeight = (page: HTMLElement) => {
    const written = page.firstElementChild!.className.split(' ').find((name) => name.startsWith('min-h-['))!
    const under = /100%-(\d+)px/.exec(written)
    return under ? Math.min(STAGE.reference, STAGE.view - STAGE.top - Number(under[1])) : STAGE.reference
  }
  const roomOf = (element: Element | null) => (element?.hasAttribute('data-needed') ? STAGE.room : 0)
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
    },
  )
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(STAGE.view)
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) {
    return this.hasAttribute('data-stage-end') ? roomOf(this) : 0
  })
  vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockImplementation(function (this: HTMLElement) {
    const content = STAGE.top + Math.max(text, minHeight(this))
    return Math.max(STAGE.view, content + roomOf(this.querySelector('[data-stage-end]')))
  })
}

test('a note that fits the stage does not scroll', () => {
  stageOf(28)
  const { container } = render(<Page zoom={100}>Uma linha</Page>)
  const page = screen.getByRole('article')

  expect(page.scrollHeight).toBe(page.clientHeight)
  expect(container.querySelector('[data-stage-end]')).not.toHaveAttribute('data-needed')
})

// A text a little taller than the stage: a sheet with the reference's height
// would go on far below it, and a margin under the sheet would be read as text.
test('the end of the sheet is the whole document', () => {
  const text = 820
  stageOf(text)
  const read = vi.fn()
  render(
    <Page zoom={100} onScrollFraction={read}>
      Texto
    </Page>,
  )
  const page = screen.getByRole('article')

  page.scrollTop = STAGE.top + text - STAGE.view
  fireEvent.scroll(page)

  expect(read).toHaveBeenLastCalledWith(1)
  expect(page.firstElementChild!.className).not.toMatch(/(^| |:)m[by]-/)
})
