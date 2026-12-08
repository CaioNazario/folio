import { afterEach, expect, test, vi } from 'vitest'
import { watchSize } from './watchSize'

// jsdom has no layout: the observer is replaced, and the test plays a resize.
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

afterEach(() => vi.clearAllMocks())

function stage(width: number, height: number) {
  const element = document.createElement('div')
  Object.defineProperty(element, 'clientWidth', { value: width, configurable: true })
  Object.defineProperty(element, 'clientHeight', { value: height, configurable: true })
  return element
}

const resize = (element: HTMLElement, property: 'clientWidth' | 'clientHeight', value: number) => {
  Object.defineProperty(element, property, { value, configurable: true })
  notify()
}

test('refits when the stage height changes', () => {
  const element = stage(800, 600)
  const refit = vi.fn()
  watchSize(element, refit)

  resize(element, 'clientHeight', 400)

  expect(refit).toHaveBeenCalledTimes(1)
})

test('refits when the stage width changes', () => {
  const element = stage(800, 600)
  const refit = vi.fn()
  watchSize(element, refit)

  resize(element, 'clientWidth', 500)

  expect(refit).toHaveBeenCalledTimes(1)
})

test('does not refit when the stage keeps its size', () => {
  const element = stage(800, 600)
  const refit = vi.fn()
  watchSize(element, refit)

  notify()

  expect(refit).not.toHaveBeenCalled()
})
