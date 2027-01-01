import { act, render } from '@testing-library/react'
import { afterEach, expect, test, vi } from 'vitest'
import { StageEnd } from './components/StageEnd'

afterEach(() => {
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

const ROOM = 178

test('only content taller than its container is marked as overflowing', () => {
  let notify = () => {}
  vi.stubGlobal(
    'ResizeObserver',
    class {
      constructor(callback: () => void) {
        notify = callback
      }
      observe() {}
      disconnect() {}
    },
  )
  let content = 600
  const roomHeight = (element: Element | null) => (element?.hasAttribute('data-needed') ? ROOM : 0)
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(600)
  vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockImplementation(function (this: HTMLElement) {
    return roomHeight(this)
  })
  vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockImplementation(function (this: HTMLElement) {
    return Math.max(600, content + roomHeight(this.querySelector('[data-stage-end]')))
  })
  const { container } = render(<StageEnd />)
  const room = container.querySelector('[data-stage-end]')

  act(() => notify())
  expect(room).not.toHaveAttribute('data-needed')

  content = 601
  act(() => notify())
  act(() => notify())
  expect(room).toHaveAttribute('data-needed')
})

test('a room put elsewhere is the same element, measured again', () => {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
    },
  )
  let end = 500
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(600)
  vi.spyOn(HTMLElement.prototype, 'scrollHeight', 'get').mockImplementation(() => Math.max(600, end))
  const { container, rerender } = render(<StageEnd style={{ top: end }} />)
  const room = container.querySelector('[data-stage-end]')
  expect(room).not.toHaveAttribute('data-needed')

  end = 900
  rerender(<StageEnd style={{ top: end }} />)

  expect(container.querySelector('[data-stage-end]')).toBe(room)
  expect(room).toHaveAttribute('data-needed')
})
