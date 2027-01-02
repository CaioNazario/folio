import { afterEach, expect, test, vi } from 'vitest'
import { openDocx } from './docxEngine'

// docx-preview does not run in jsdom: a long first page and a short last one,
// unless a test asks for other pages.
const rendered = vi.hoisted(() => ({ heights: [1000, 300] }))

vi.mock('docx-preview', () => ({
  renderAsync: async (_bytes: ArrayBuffer, host: HTMLElement) => {
    host.innerHTML = rendered.heights.map((height) => `<section class="docx" data-height="${height}"><article>Texto</article></section>`).join('')
  },
}))

const VIEW = 600
const ROOM = 178

const stageHeight = { value: VIEW }
const observers: (() => void)[] = []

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
    clientHeight: { get: () => stageHeight.value },
    clientWidth: { value: 800 },
    scrollHeight: { get: height },
    scrollTop: { get: () => top, set: (value: number) => (top = Math.max(0, Math.min(value, height() - stageHeight.value))) },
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
    constructor(callback: () => void) {
      observers.push(callback)
    }
    observe() {}
    disconnect() {}
  },
)

afterEach(() => {
  vi.restoreAllMocks()
  document.body.innerHTML = ''
  rendered.heights = [1000, 300]
  stageHeight.value = VIEW
  observers.length = 0
})

test('a document kept on a short last page opens on it', async () => {
  const onPages = vi.fn()
  const events = { onPages, onFailed: vi.fn(), onLink: vi.fn(), onPassword: vi.fn() }

  const session = openDocx(stage(), new ArrayBuffer(1), { page: 2, zoom: 100 }, events)

  await vi.waitFor(() => expect(onPages).toHaveBeenCalled())
  expect(onPages).toHaveBeenLastCalledWith({ current: 2, total: 2 })
  session.close()
})

test('the page gone to is the one reported until the person scrolls', async () => {
  rendered.heights = [100, 100, 1000]
  const onPages = vi.fn()
  const events = { onPages, onFailed: vi.fn(), onLink: vi.fn(), onPassword: vi.fn() }
  const container = stage()
  const session = openDocx(container, new ArrayBuffer(1), { page: 1, zoom: 100 }, events)
  await vi.waitFor(() => expect(onPages).toHaveBeenCalled())
  const scrolled = async () => {
    container.dispatchEvent(new Event('scroll'))
    await new Promise((resolve) => requestAnimationFrame(resolve))
  }

  session.goTo(2)
  await scrolled()
  expect(onPages).toHaveBeenLastCalledWith({ current: 2, total: 3 })

  // A new fit (a zoom, the keyboard closing) keeps it.
  session.setZoom(120)
  await scrolled()
  expect(onPages).toHaveBeenLastCalledWith({ current: 2, total: 3 })

  container.scrollTop += 300
  await scrolled()
  expect(onPages).toHaveBeenLastCalledWith({ current: 3, total: 3 })
  session.close()
})

const nextFrame = () => new Promise((resolve) => requestAnimationFrame(resolve))

async function openOn(page: number | null) {
  const onPages = vi.fn()
  const events = { onPages, onFailed: vi.fn(), onLink: vi.fn(), onPassword: vi.fn() }
  const container = stage()
  const session = openDocx(container, new ArrayBuffer(1), { page, zoom: 100 }, events)
  await vi.waitFor(() => expect(onPages).toHaveBeenCalled())
  const scrolled = async () => {
    container.dispatchEvent(new Event('scroll'))
    await nextFrame()
  }
  return { onPages, container, session, scrolled }
}

test('a document kept on a short page opens on it and stays there', async () => {
  rendered.heights = [100, 100, 1000]
  const { onPages, session, scrolled } = await openOn(2)
  expect(onPages).toHaveBeenLastCalledWith({ current: 2, total: 3 })

  await scrolled()
  expect(onPages).toHaveBeenLastCalledWith({ current: 2, total: 3 })
  session.close()
})

test('a stage that grows keeps the page the person scrolled to', async () => {
  const { onPages, container, session } = await openOn(null)
  container.scrollTop = 2000
  container.dispatchEvent(new Event('scroll'))

  // Before any frame: the browser clamps the scroll, and says so, and only
  // then tells the stage grew.
  stageHeight.value = 900
  const asked = container.scrollTop
  container.scrollTop = asked
  container.dispatchEvent(new Event('scroll'))
  await nextFrame()
  observers.forEach((resized) => resized())

  expect(container.scrollTop).toBe(578)
  expect(onPages).toHaveBeenLastCalledWith({ current: 2, total: 2 })
  session.close()
})

test('a zoom keeps where in the page the person is, not only the page', async () => {
  const { container, session, scrolled } = await openOn(null)
  container.scrollTop = 500
  await scrolled()

  session.setZoom(120)

  expect(container.scrollTop).toBe(500)
  session.close()
})

const sections = (container: HTMLElement) => [...container.querySelectorAll<HTMLElement>('section.docx')]

// A zoom in jsdom moves nothing: the pages are given their new height.
const zoomOutByHalf = (container: HTMLElement) => sections(container).forEach((page) => (page.dataset.height = String(Number(page.dataset.height) / 2)))

test('a zoom keeps a page gone to at the top, though the end of the document stopped short of it', async () => {
  const { container, session } = await openOn(2)
  expect(container.scrollTop).toBe(878)
  zoomOutByHalf(container)

  session.setZoom(50)

  expect(container.scrollTop).toBe(488)
  session.close()
})

test('two zooms before the scroll is reported keep the same point of the same page', async () => {
  const { container, session, scrolled } = await openOn(null)
  container.scrollTop = 500
  await scrolled()
  container.scrollTop = 878

  session.setZoom(120)
  expect(container.scrollTop).toBe(500)
  session.setZoom(150)

  expect(container.scrollTop).toBe(500)
  session.close()
})

test('entering fullscreen at 80% of a long page shows that page from the top, and it stays the one reported', async () => {
  stageHeight.value = 300
  const { container, session, onPages, scrolled } = await openOn(null)
  container.scrollTop = 800
  await scrolled()
  expect(onPages).toHaveBeenLastCalledWith({ current: 1, total: 2 })

  session.setWholePage(true)
  await scrolled()
  expect(container.scrollTop).toBe(0)
  // The window's own resize, which comes after.
  stageHeight.value = 400
  observers.forEach((resized) => resized())
  await scrolled()

  expect(container.scrollTop).toBe(0)
  expect(onPages).toHaveBeenLastCalledWith({ current: 1, total: 2 })
  session.close()
})

const zoomInTwice = (container: HTMLElement) => sections(container).forEach((page) => (page.dataset.height = String(Number(page.dataset.height) * 2)))

test('a zoom cut short by the end of the document does not lose the point of the page', async () => {
  const { container, session, scrolled } = await openOn(null)
  container.scrollTop = 878
  await scrolled()
  zoomInTwice(container)
  session.setZoom(200)
  await scrolled()
  zoomOutByHalf(container)

  session.setZoom(100)

  expect(container.scrollTop).toBe(878)
  session.close()
})

test('a zoom after going back to the top stays at the top', async () => {
  const { container, session, scrolled } = await openOn(null)
  container.scrollTop = 500
  await scrolled()
  container.scrollTop = 0
  await scrolled()

  session.setZoom(120)

  expect(container.scrollTop).toBe(0)
  session.close()
})
