import { afterEach, expect, test, vi } from 'vitest'
import { openDocx } from './docxEngine'

// docx-preview does not run in jsdom: a long first page and a short last one.
vi.mock('docx-preview', () => ({
  renderAsync: async (_bytes: ArrayBuffer, host: HTMLElement) => {
    host.innerHTML = [1000, 300].map((height) => `<section class="docx" data-height="${height}"><article>Texto</article></section>`).join('')
  },
}))

const VIEW = 600
const ROOM = 178

// The layout the scroll needs: pages stacked, and a scroll that stops at the
// end of the content, with the room of the buttons only when it is shown.
function stage() {
  const container = document.body.appendChild(document.createElement('div'))
  const room = container.appendChild(document.createElement('div'))
  room.setAttribute('data-stage-end', '')
  const roomHeight = () => (room.hasAttribute('data-needed') ? ROOM : 0)
  const height = () => 1300 + roomHeight()
  let top = 0
  Object.defineProperties(room, { offsetHeight: { get: roomHeight } })
  Object.defineProperties(container, {
    clientHeight: { value: VIEW },
    clientWidth: { value: 800 },
    scrollHeight: { get: height },
    scrollTop: { get: () => top, set: (value: number) => (top = Math.max(0, Math.min(value, height() - VIEW))) },
  })
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    const before = this.previousElementSibling as HTMLElement | null
    const size = Number((this as HTMLElement).dataset.height ?? 0)
    const y = size ? Number(before?.dataset.height ?? 0) - top : 0
    return { top: y, bottom: y + size, left: 0, right: 0, width: 0, height: size, x: 0, y, toJSON: () => ({}) }
  })
  return container
}

vi.stubGlobal(
  'ResizeObserver',
  class {
    observe() {}
    disconnect() {}
  },
)

afterEach(() => {
  vi.restoreAllMocks()
  document.body.innerHTML = ''
})

test('a document kept on a short last page opens on it', async () => {
  const onPages = vi.fn()
  const events = { onPages, onFailed: vi.fn(), onLink: vi.fn(), onPassword: vi.fn() }

  const session = openDocx(stage(), new ArrayBuffer(1), { page: 2, zoom: 100 }, events)

  await vi.waitFor(() => expect(onPages).toHaveBeenCalled())
  expect(onPages).toHaveBeenLastCalledWith({ current: 2, total: 2 })
  session.close()
})
