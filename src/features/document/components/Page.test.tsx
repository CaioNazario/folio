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
