import { emit } from '@tauri-apps/api/event'
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// The library of the Home (Design/specs/04-home.md).
function entry(id: string, over: Partial<LibraryDocument> = {}): LibraryDocument {
  const base = { id, name: `${id}.txt`, format: 'txt' as const, valid: true, protected: false, size: 1, modifiedAt: Date.UTC(2024, 5, 1) }
  return { ...base, path: [], title: id, section: null, author: null, subjects: [], language: null, documentDate: null, project: null, openedAt: null, progress: null, ...over }
}

const WORK = entry('d-v3', { name: 'Trabalho v3.txt', title: 'Trabalho v3', author: 'Caio Nazario', progress: 0.34 })
const listing = (...documents: LibraryDocument[]) => () => ({ documents })

function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands({ query_library: listing(WORK), ...overrides }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  return { calls, user: userEvent.setup() }
}

const main = () => within(screen.getByRole('main'))
const opened = async () => within(await screen.findByRole('main'))
const grid = async () => (await opened()).findByRole('list', { name: pt.library.all })
const item = async (title: string) => within(await grid()).getByRole('button', { name: new RegExp(`^${title}`) })

// jsdom has no layout: the grid gets a width, its place follows the scroll and
// the observers of size are told by hand.
let gridWidth = 1042
const resized = new Set<() => void>()
const spies: { mockRestore: () => void }[] = []

function stubLayout() {
  gridWidth = 1042
  vi.stubGlobal(
    'ResizeObserver',
    class {
      report: () => void
      constructor(report: () => void) {
        this.report = report
      }
      observe = () => void resized.add(this.report)
      unobserve = () => {}
      disconnect = () => void resized.delete(this.report)
    },
  )
  const rect = Element.prototype.getBoundingClientRect
  const width = vi.spyOn(Element.prototype, 'clientWidth', 'get').mockImplementation(function (this: Element) {
    return this.tagName === 'UL' ? gridWidth : 0
  })
  const place = vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    const area = this.tagName === 'UL' ? this.closest('[data-scroller]') : null
    return area ? new DOMRect(0, -area.scrollTop) : rect.call(this)
  })
  spies.push(width, place)
}

const resize = (width: number) =>
  act(() => {
    gridWidth = width
    resized.forEach((report) => report())
  })

const scrollTo = (top: number) => {
  scroller().scrollTop = top
  fireEvent.scroll(scroller())
}

// Row 100 of six columns of 155px, and the same document in three columns.
const ROW_100_OF_SIX = 32840
const ROW_200_OF_THREE = 64680
const drawn = async (title: string) => within(await grid()).queryByRole('button', { name: new RegExp(`^${title}(?!\\d)`) })
const openFromSidebar = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(within(screen.getByRole('complementary')).getByRole('button', { name: 'Trabalho v3.txt' }))
  expect(await screen.findByText('Conteúdo do trabalho')).toBeInTheDocument()
}
const goHome = (user: ReturnType<typeof userEvent.setup>) => user.click(screen.getByRole('button', { name: pt.sidebar.home }))

afterEach(() => {
  vi.useRealTimers()
  vi.unstubAllGlobals()
  spies.splice(0).forEach((spy) => spy.mockRestore())
})

test('the home lists every document with author, format and progress', async () => {
  renderApp({ query_library: listing(WORK, entry('d-ref', { title: 'Referências', format: 'md' })) })

  const work = await item('Trabalho v3')
  expect(work).toHaveTextContent('Caio Nazario')
  expect(work).toHaveTextContent('txt· 34%')
  expect(await item('Referências')).toHaveTextContent(pt.library.noAuthor)
  expect(within(screen.getByRole('complementary')).getByRole('button', { name: pt.library.all })).toHaveAttribute('aria-current', 'page')
})

test('a document without progress shows its year', async () => {
  const declared = entry('declared', { documentDate: Date.UTC(1899, 0, 1) })
  renderApp({ query_library: listing(entry('plain'), declared) })

  expect(await item('plain')).toHaveTextContent('· 2024')
  expect(await item('declared')).toHaveTextContent('· 1899')
})

test('an empty workspace invites to import', async () => {
  renderApp({ query_library: listing() })

  expect(await (await opened()).findByText(pt.library.empty)).toBeInTheDocument()
  expect(main().queryByRole('list', { name: pt.library.all })).not.toBeInTheDocument()
})

test('a failure to list offers to try again', async () => {
  let failing = true
  const { user } = renderApp({
    query_library: () => {
      if (failing) throw { kind: 'NoWorkspaceOpen' }
      return { documents: [WORK] }
    },
  })

  expect(await (await opened()).findByText(pt.library.loadFailed)).toBeInTheDocument()
  failing = false
  await user.click(main().getByRole('button', { name: pt.document.stage.retry }))

  expect(await item('Trabalho v3')).toBeInTheDocument()
})

test('loading appears only after 300 ms', async () => {
  vi.useFakeTimers()
  renderApp({ query_library: () => new Promise(() => {}) })

  // The Home shows once the workspace is open; its 300 ms count from there.
  while (!screen.queryByRole('main')) await act(() => vi.advanceTimersByTimeAsync(1))
  await act(() => vi.advanceTimersByTimeAsync(250))
  expect(main().queryByText(pt.library.loading)).not.toBeInTheDocument()
  await act(() => vi.advanceTimersByTimeAsync(100))

  expect(main().getByText(pt.library.loading)).toBeInTheDocument()
})

test('the library refreshes when library-changed arrives', async () => {
  let documents = [WORK]
  renderApp({ query_library: () => ({ documents }) })
  await item('Trabalho v3')

  documents = [entry('d-v3', { title: 'Título lido depois' })]
  await act(() => emit('library-changed'))

  expect(await item('Título lido depois')).toBeInTheDocument()
})

const MANY = [WORK, ...Array.from({ length: 4999 }, (_, index) => entry(`doc-${index + 1}`))]
const scroller = () => screen.getByRole('list', { name: pt.library.all }).closest<HTMLElement>('[data-scroller]')!

test('opening a document and coming back keeps the scroll', async () => {
  const { user } = renderApp({ query_library: () => ({ documents: MANY }) })
  await item('Trabalho v3')

  scroller().scrollTop = 120
  fireEvent.scroll(scroller())
  await user.click(await item('Trabalho v3'))
  expect(await screen.findByText('Conteúdo do trabalho')).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  expect(await item('Trabalho v3')).toBeInTheDocument()
  expect(scroller().scrollTop).toBe(120)
})

test('thousands of documents keep few items in the DOM', async () => {
  renderApp({ query_library: () => ({ documents: MANY }) })

  const list = await grid()
  await waitFor(() => expect(within(list).getAllByRole('listitem').length).toBeGreaterThan(0))

  expect(within(list).getAllByRole('listitem').length).toBeLessThan(60)
  expect(within(list).getAllByRole('listitem')[0]).toHaveAttribute('aria-setsize', '5000')
})

test('the context menu of an item has the actions of the document', async () => {
  const { user } = renderApp()
  const actions = [pt.document.rename, pt.document.showInFolder, pt.document.copyFile, pt.document.properties, pt.document.trash]
  const menuItems = () => screen.getAllByRole('menuitem').map((entry) => entry.textContent)

  fireEvent.contextMenu(await item('Trabalho v3'))
  expect(menuItems()).toEqual(actions)
  await user.keyboard('{Escape}')
  await user.click(main().getByRole('button', { name: pt.library.moreActions.replace('{{name}}', 'Trabalho v3') }))

  expect(menuItems()).toEqual(actions)
})

const asked = (calls: { cmd: string }[]) => calls.filter((call) => call.cmd === 'query_library').length
const progress = () => act(() => emit('scan-progress', { dirs: 1, documents: 1 }))

test('the library fills while the first scan runs', async () => {
  let documents: LibraryDocument[] = []
  const { calls } = renderApp({ query_library: () => ({ documents }) })
  expect(await (await opened()).findByText(pt.library.empty)).toBeInTheDocument()
  vi.useFakeTimers()
  const before = asked(calls)

  documents = [WORK]
  for (let found = 0; found < 4; found++) await progress()
  await act(() => vi.advanceTimersByTimeAsync(0))
  expect(asked(calls)).toBe(before + 1)
  expect(main().getByRole('button', { name: /^Trabalho v3/ })).toBeInTheDocument()

  documents = [WORK, entry('later')]
  await act(() => vi.advanceTimersByTimeAsync(1000))
  expect(asked(calls)).toBe(before + 2)
  expect(main().getByRole('button', { name: /^later/ })).toBeInTheDocument()
  await act(() => vi.advanceTimersByTimeAsync(5000))
  expect(asked(calls)).toBe(before + 2)
})

test('a workspace still being scanned does not say it is empty', async () => {
  renderApp({ query_library: listing() })
  expect(await (await opened()).findByText(pt.library.empty)).toBeInTheDocument()

  await progress()
  expect(await main().findByText(pt.library.loading)).toBeInTheDocument()
  expect(main().queryByText(pt.library.empty)).not.toBeInTheDocument()
  await act(() => emit('scan-finished'))

  expect(await main().findByText(pt.library.empty)).toBeInTheDocument()
})

test('a failure after an empty list offers to try again', async () => {
  let failing = false
  renderApp({
    query_library: () => {
      if (failing) throw { kind: 'NoWorkspaceOpen' }
      return { documents: [] }
    },
  })
  expect(await (await opened()).findByText(pt.library.empty)).toBeInTheDocument()

  failing = true
  await act(() => emit('library-changed'))

  expect(await main().findByText(pt.library.loadFailed)).toBeInTheDocument()
  expect(main().getByRole('button', { name: pt.document.stage.retry })).toBeInTheDocument()
})

test('coming back scrolled draws the items in view at once', async () => {
  stubLayout()
  const { user } = renderApp({ query_library: () => ({ documents: MANY }) })
  await grid()
  scrollTo(ROW_100_OF_SIX)

  await openFromSidebar(user)
  await goHome(user)

  expect(await drawn('doc-600')).toBeInTheDocument()
})

test('changing the number of columns keeps the first visible document', async () => {
  stubLayout()
  const { user } = renderApp({ query_library: () => ({ documents: MANY }) })
  await grid()
  scrollTo(ROW_100_OF_SIX)

  await resize(500)
  expect(scroller().scrollTop).toBeCloseTo(ROW_200_OF_THREE, 0)
  expect(await drawn('doc-600')).toBeInTheDocument()
  await openFromSidebar(user)
  gridWidth = 1042
  await goHome(user)

  expect(await drawn('doc-600')).toBeInTheDocument()
  expect(scroller().scrollTop).toBeCloseTo(ROW_100_OF_SIX, 0)
})

test('a refresh that reorders the list keeps the focus', async () => {
  let documents = [WORK, entry('second'), entry('third')]
  renderApp({ query_library: () => ({ documents }) })
  const name = pt.library.moreActions.replace('{{name}}', 'Trabalho v3')
  const button = await (await opened()).findByRole('button', { name })
  button.focus()

  documents = [entry('second'), entry('third'), WORK]
  await act(() => emit('library-changed'))
  await waitFor(() => expect(within(main().getByRole('list')).getAllByRole('listitem')[2]).toHaveTextContent('Trabalho v3'))

  expect(main().getByRole('button', { name })).toHaveFocus()
})
