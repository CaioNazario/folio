import { fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { Page } from './components/Page'

// A text of 2000px in a page of 600px, followed by the 178px of room the
// floating buttons take: the last line is at the bottom at 1400px.
const TEXT = 2000
const VIEW = 600
const ROOM = 178

beforeEach(() => {
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(VIEW)
  vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockReturnValue(TEXT + ROOM)
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) {
    return this.hasAttribute('data-stage-end') ? ROOM : 0
  })
})
afterEach(() => vi.restoreAllMocks())

test('reading the last line is the whole document, whatever room the buttons take', () => {
  const read = vi.fn()
  render(
    <Page zoom={100} onScrollFraction={read}>
      Texto
    </Page>,
  )
  const page = screen.getByRole('article')

  page.scrollTop = TEXT - VIEW
  fireEvent.scroll(page)

  expect(read).toHaveBeenLastCalledWith(1)
})

test('a place kept before the buttons opens where it was', () => {
  render(
    <Page zoom={100} initialScroll={0.5}>
      Texto
    </Page>,
  )

  expect(screen.getByRole('article').scrollTop).toBe((TEXT - VIEW) / 2)
})

test('a text that fits the stage does not scroll for the buttons', () => {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
    },
  )
  // 500px of text in the 600px page: the room would be all there is to scroll.
  vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockReturnValue(VIEW)
  const { container } = render(<Page zoom={100}>Texto</Page>)
  const room = container.querySelector('[data-stage-end]')

  expect(room).toHaveClass('hidden', 'data-needed:block')
  expect(room).not.toHaveAttribute('data-needed')
  vi.unstubAllGlobals()
})
