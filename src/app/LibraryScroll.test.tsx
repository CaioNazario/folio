import { emit } from '@tauri-apps/api/event'
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, stubIntersection } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// Fast scrolls of the Home (Design/specs/04-home.md, "Todos os documentos").
const DOCUMENTS = Array.from({ length: 5000 }, (_, index) => {
  const base = { id: `d${index}`, name: `d${index}.epub`, title: `Livro ${index}`, format: 'epub' as const }
  return { ...base, valid: true, protected: false, size: 1, modifiedAt: 1, subjects: [], section: null } as unknown as LibraryDocument
})

// The clock of the scroll: each step says how long after the last one it came.
let now = 0
let listed = DOCUMENTS
// Where the grid starts in the column: it grows when something appears above it.
let start = 0
const spies: { mockRestore: () => void }[] = []

// jsdom has no layout: the grid gets a width and follows the scroll.
function stubLayout() {
  const rect = Element.prototype.getBoundingClientRect
  const width = vi.spyOn(Element.prototype, 'clientWidth', 'get').mockImplementation(function (this: Element) {
    return this.tagName === 'UL' ? 1042 : 0
  })
  const place = vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    const area = this.tagName === 'UL' ? this.closest('[data-scroller]') : null
    return area ? new DOMRect(0, start - area.scrollTop) : rect.call(this)
  })
  const offset = vi.spyOn(HTMLElement.prototype, 'offsetTop', 'get').mockImplementation(() => start)
  spies.push(width, place, offset, vi.spyOn(performance, 'now').mockImplementation(() => now))
}

beforeEach(() => {
  now = 1000
  start = 0
  listed = DOCUMENTS
  stubLayout()
  stubIntersection(true)
  Object.assign(URL, { createObjectURL: () => 'blob:cover', revokeObjectURL: () => {} })
})

afterEach(() => {
  vi.unstubAllGlobals()
  spies.splice(0).forEach((spy) => spy.mockRestore())
})

async function home() {
  const calls = mockCommands(workspaceCommands({ query_library: () => ({ documents: listed }), document_cover: () => new ArrayBuffer(0) }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const list = await within(await screen.findByRole('main')).findByRole('list', { name: pt.library.all })
  await waitFor(() => expect(wholes(list).length).toBeGreaterThan(0))
  const asked = () => calls.filter((call) => call.cmd === 'document_cover').length
  return { list, area: list.closest<HTMLElement>('[data-scroller]')!, asked }
}

const wholes = (list: HTMLElement) => within(list).queryAllByRole('listitem')
const plains = (list: HTMLElement) => list.querySelectorAll('li[aria-hidden="true"]')

function scroll(area: HTMLElement, steps: number, px: number, ms: number) {
  for (let step = 0; step < steps; step += 1) {
    now += ms
    area.scrollTop += px
    fireEvent.scroll(area)
  }
}

const fast = (area: HTMLElement, steps = 4) => scroll(area, steps, 1500, 16)

test('a fast scroll shows plain items and the whole ones when it stops', async () => {
  const { list, area } = await home()

  fast(area)
  expect(wholes(list)).toHaveLength(0)
  expect(plains(list).length).toBeGreaterThan(0)

  await waitFor(() => expect(plains(list)).toHaveLength(0))
  expect(wholes(list)[0]).toHaveAttribute('aria-setsize', '5000')
  expect(wholes(list).length).toBeGreaterThan(0)
})

test('a slow scroll never shows plain items', async () => {
  const { list, area } = await home()

  // 8,750 px/s, the fast wheel.
  for (let step = 0; step < 20; step += 1) {
    scroll(area, 1, 140, 16)
    expect(plains(list)).toHaveLength(0)
  }
  // A single step of one screen.
  scroll(area, 1, 900, 500)
  expect(plains(list)).toHaveLength(0)
})

test('the focused document stays whole during a fast scroll', async () => {
  const { list, area } = await home()
  const button = within(list).getByRole('button', { name: /^Livro 0(?!\d)/ })
  act(() => button.focus())

  fast(area, 8)

  expect(plains(list).length).toBeGreaterThan(0)
  expect(button).toBeInTheDocument()
  expect(button).toHaveFocus()
  await waitFor(() => expect(plains(list)).toHaveLength(0))
  expect(button).toHaveFocus()
})

test('no cover is asked for during a fast scroll', async () => {
  const { area, asked } = await home()
  await waitFor(() => expect(asked()).toBeGreaterThan(0))
  // The first step does not tell a drag from a wheel yet.
  fast(area, 3)
  await act(() => new Promise((done) => setTimeout(done, 20)))
  const before = asked()

  fast(area, 10)
  await act(() => new Promise((done) => setTimeout(done, 20)))

  expect(asked()).toBe(before)
})

test('a jump is not undone when something appears above the grid', async () => {
  const { area } = await home()
  scroll(area, 1, 900, 500)

  start = 100
  scroll(area, 1, 20_000, 500)

  expect(area.scrollTop).toBeCloseTo(20_900, 0)
})

test('a list drawn during a fast drag keeps the plain items', async () => {
  const { list, area } = await home()
  fast(area)
  const height = list.style.height

  // The reader moved on, and the event of that scroll is still to come.
  area.scrollTop += 1500
  now += 300
  listed = [...DOCUMENTS, ...DOCUMENTS.map((document) => ({ ...document, id: `${document.id}-copy` }))]
  await act(async () => {
    await emit('library-changed')
    await new Promise((done) => setTimeout(done, 10))
  })

  expect(list.style.height).not.toBe(height)
  expect(plains(list).length).toBeGreaterThan(0)
})
