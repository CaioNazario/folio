import { emit } from '@tauri-apps/api/event'
import { act, fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { LibraryQuery } from '@/lib/bindings/LibraryQuery'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// "Pesquisa" of the Home (Design/specs/04-home.md).
function entry(title: string, over: Partial<LibraryDocument> = {}): LibraryDocument {
  const empty = { path: [], section: null, author: null, subjects: [], language: null, documentDate: null, project: null, openedAt: null, progress: null }
  return { ...empty, id: title, name: `${title}.txt`, title, format: 'txt', size: 10, modifiedAt: 0, valid: true, protected: false, ...over }
}

const ALL = [entry('Dom Casmurro', { id: 'd-v3', openedAt: Date.now() }), entry('Moby-Dick')]
const COUNTS = { authors: [], subjects: [], formats: [], projects: [], languages: [{ value: 'pt', count: 1 }, { value: '', count: 1 }] }

afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
})

type Query = Partial<LibraryQuery>
type Answer = (query: Query) => unknown

const matching: Answer = ({ text = '' }) => ({ documents: ALL.filter(({ title }) => title.toLowerCase().includes(text.trim().toLowerCase())), counts: COUNTS })

function renderApp(answer: Answer = matching) {
  const calls = mockCommands(workspaceCommands({ query_library: (args) => answer((args as { query: Query }).query) }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const searches = () =>
    calls
      .filter(({ cmd }) => cmd === 'query_library')
      .map(({ args }) => (args as { query: Query }).query)
      .filter(({ text }) => text !== undefined)
  return { searches, user: userEvent.setup() }
}

const field = () => screen.findByRole('searchbox', { name: pt.library.search })
const grid = () => screen.getByRole('list', { name: /Todos os documentos|resultado/ })
const titles = () => within(grid()).getAllByRole('listitem').map((item) => item.textContent)
const continueReading = () => screen.queryByRole('list', { name: pt.library.continueReading })

async function chooseScope(user: ReturnType<typeof userEvent.setup>, name: string) {
  await user.click(await screen.findByRole('button', { name: /^Pesquisar em/ }))
  await user.click(await screen.findByRole('menuitemradio', { name }))
}

test('typing filters after 150 ms', async () => {
  const { searches } = renderApp()
  await screen.findByRole('list', { name: pt.library.all })
  const input = await field()
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })

  fireEvent.change(input, { target: { value: 'mo' } })
  await act(() => vi.advanceTimersByTimeAsync(100))
  fireEvent.change(input, { target: { value: 'moby' } })
  await act(() => vi.advanceTimersByTimeAsync(149))
  expect(searches()).toEqual([])
  await act(() => vi.advanceTimersByTimeAsync(1))

  expect(searches()).toEqual([{ text: 'moby', scope: 'all' }])
  expect(screen.getByRole('heading', { name: '1 resultado' })).toBeInTheDocument()
  expect(screen.getByRole('main').querySelector('[aria-live="polite"]')).toHaveTextContent('1 resultado')
  expect(titles()).toHaveLength(1)
})

test('only spaces are no search', async () => {
  const { searches, user } = renderApp()

  await user.type(await field(), '   ')
  await act(() => new Promise((resolve) => setTimeout(resolve, 200)))

  expect(searches()).toEqual([])
  expect(screen.getByRole('heading', { name: pt.library.all, level: 2 })).toBeInTheDocument()
})

test('the scope is sent with the text', async () => {
  const { searches, user } = renderApp()
  await user.type(await field(), 'moby')
  await screen.findByRole('heading', { name: '1 resultado' })

  await chooseScope(user, pt.library.scope.author)

  await vi.waitFor(() => expect(searches()).toContainEqual({ text: 'moby', scope: 'author' }))
  await vi.waitFor(async () => expect(await field()).toHaveFocus())
  expect(await field()).toHaveValue('moby')
})

test('Escape clears the text', async () => {
  const { user } = renderApp()
  await user.type(await field(), 'moby')
  await screen.findByRole('heading', { name: '1 resultado' })

  await user.keyboard('{Escape}')

  expect(await field()).toHaveValue('')
  expect(screen.getByRole('heading', { name: pt.library.all, level: 2 })).toBeInTheDocument()
  expect(titles()).toHaveLength(2)
  expect(screen.queryByRole('button', { name: pt.library.clearSearch })).not.toBeInTheDocument()
})

test('nothing found offers to clear the filters', async () => {
  const { searches, user } = renderApp()
  await chooseScope(user, pt.library.scope.title)
  await user.type(await field(), 'xyz')

  expect(await screen.findByRole('heading', { name: '0 resultados' })).toBeInTheDocument()
  expect(screen.getByText(pt.library.noMatch)).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.library.clearFilters }))

  expect(await field()).toHaveValue('')
  expect(titles()).toHaveLength(2)
  await user.type(await field(), 'dom')
  await screen.findByRole('heading', { name: '1 resultado' })
  expect(searches().at(-1)).toEqual({ text: 'dom', scope: 'title' })
})

test('a failed search can be tried again', async () => {
  let broken = true
  const { user } = renderApp((query) => {
    if (query.text && broken) throw new Error('no')
    return matching(query)
  })
  await user.type(await field(), 'moby')
  expect(await screen.findByText(pt.library.loadFailed)).toBeInTheDocument()
  expect(screen.getByRole('heading', { name: pt.library.resultsTitle })).toBeInTheDocument()

  broken = false
  await user.click(screen.getByRole('button', { name: pt.document.stage.retry }))

  expect(await screen.findByRole('heading', { name: '1 resultado' })).toBeInTheDocument()
  expect(await field()).toHaveFocus()
})

test('opening a document and coming back keeps the search', async () => {
  const { user } = renderApp()
  await user.type(await field(), 'moby')
  await screen.findByRole('heading', { name: '1 resultado' })

  await user.click(within(grid()).getByRole('button', { name: /^Moby-Dick/ }))
  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  expect(await field()).toHaveValue('moby')
  expect(await screen.findByRole('heading', { name: '1 resultado' })).toBeInTheDocument()
  expect(titles()).toHaveLength(1)
})

test('continue reading leaves during a search', async () => {
  const { user } = renderApp()
  await screen.findByRole('list', { name: pt.library.continueReading })

  await user.type(await field(), 'moby')
  await screen.findByRole('heading', { name: '1 resultado' })
  expect(continueReading()).not.toBeInTheDocument()

  await user.click(screen.getByRole('button', { name: pt.library.clearSearch }))
  expect(continueReading()).toBeInTheDocument()
})

test('an older answer does not replace a newer one', async () => {
  let release = () => {}
  const { searches, user } = renderApp((query) => {
    if (query.text !== 'dom') return matching(query)
    return new Promise((resolve) => (release = () => resolve(matching(query))))
  })
  await user.type(await field(), 'dom')
  await vi.waitFor(() => expect(searches()).toHaveLength(1))

  await user.clear(await field())
  await user.type(await field(), 'moby')
  await act(() => new Promise((resolve) => setTimeout(resolve, 200)))
  await act(async () => release())

  expect(await screen.findByRole('heading', { name: '1 resultado' })).toBeInTheDocument()
  expect(titles()).toEqual([expect.stringContaining('Moby-Dick')])
})

test('the covers of the sidebar stay during a search', async () => {
  const { user } = renderApp()
  const recent = () => screen.getByRole('button', { name: /^Trabalho v3/ })
  await screen.findByRole('list', { name: pt.library.all })
  const before = recent().innerHTML

  await user.type(await field(), 'xyz')
  await screen.findByRole('heading', { name: '0 resultados' })

  expect(recent().innerHTML).toBe(before)
})

test('all documents in the sidebar opens the home without the search', async () => {
  const { user } = renderApp()
  const row = await screen.findByRole('button', { name: new RegExp(`^${pt.library.all}`) })
  expect(row).toHaveAttribute('aria-current', 'page')
  await user.type(await field(), 'moby')
  await screen.findByRole('heading', { name: '1 resultado' })
  expect(row).not.toHaveAttribute('aria-current')

  await user.click(row)

  expect(await field()).toHaveValue('')
  expect(row).toHaveAttribute('aria-current', 'page')
  expect(titles()).toHaveLength(2)
})

test('the language scope sends the names of the languages', async () => {
  const { searches, user } = renderApp()
  await screen.findByRole('list', { name: pt.library.all })
  await chooseScope(user, pt.library.scope.language)

  await user.type(await field(), 'port')

  await vi.waitFor(() => expect(searches()).toContainEqual({ text: 'port', scope: 'language', languageNames: { pt: 'português' } }))
})

test('a change in the library asks the search again', async () => {
  const documents = [...ALL]
  const { user } = renderApp(({ text }) => ({ documents: text ? documents.filter(({ title }) => title.startsWith('Moby')) : documents }))
  await user.type(await field(), 'moby')
  await screen.findByRole('heading', { name: '1 resultado' })

  documents.push(entry('Moby Duck'))
  await act(() => emit('library-changed'))

  expect(await screen.findByRole('heading', { name: '2 resultados' })).toBeInTheDocument()
})

// jsdom has no layout: the grid gets a width and its place follows the scroll.
// No scroll event comes by itself, as none does before the next paint.
function stubLayout() {
  const rect = Element.prototype.getBoundingClientRect
  vi.spyOn(Element.prototype, 'clientWidth', 'get').mockImplementation(function (this: Element) {
    return this.tagName === 'UL' ? 1042 : 0
  })
  vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
    const area = this.tagName === 'UL' ? this.closest('[data-scroller]') : null
    return area ? new DOMRect(0, -area.scrollTop) : rect.call(this)
  })
}

const scroller = () => document.querySelector<HTMLElement>('[data-scroller]') as HTMLElement
const many = (prefix: string, count: number) => Array.from({ length: count }, (_, at) => entry(`${prefix} ${at}`, { modifiedAt: count - at }))
const LONG: Answer = ({ text }) => ({ documents: text === 'b' ? many('Beta', 150) : many('Alfa', 200) })

async function scrolledDown() {
  await within(await screen.findByRole('list', { name: /resultado/ })).findByRole('button', { name: /^Alfa 0/ })
  scroller().scrollTop = 8000
  fireEvent.scroll(scroller())
  expect(within(grid()).queryByRole('button', { name: /^Alfa 0/ })).not.toBeInTheDocument()
}

test('a new search draws its first results at once', async () => {
  stubLayout()
  const { user } = renderApp(LONG)
  await user.type(await field(), 'a')
  await scrolledDown()

  fireEvent.change(await field(), { target: { value: 'b' } })

  await vi.waitFor(() => expect(grid().querySelector('[aria-setsize="150"]')).not.toBeNull())
  expect(scroller().scrollTop).toBe(0)
  expect(within(grid()).getByRole('button', { name: /^Beta 0/ })).toBeInTheDocument()
})

test('clearing from nothing found gives the focus to the field', async () => {
  const { user } = renderApp()
  await user.type(await field(), 'xyz')

  await user.click(await screen.findByRole('button', { name: pt.library.clearFilters }))

  expect(await field()).toHaveFocus()
})

test('the same search again keeps the place', async () => {
  stubLayout()
  const { searches, user } = renderApp(LONG)
  await user.type(await field(), 'a')
  await scrolledDown()

  await chooseScope(user, pt.library.scope.all)
  await user.type(await field(), ' ')
  await user.type(await field(), 'x{Backspace}')
  await act(() => new Promise((resolve) => setTimeout(resolve, 200)))

  expect(searches()).toHaveLength(1)
  expect(scroller().scrollTop).toBe(8000)
})

test('the focus goes to the field when the results arrive by themselves', async () => {
  const documents: LibraryDocument[] = []
  const { user } = renderApp(({ text }) => ({ documents: text ? [...documents] : ALL }))
  await user.type(await field(), 'xyz')
  const button = await screen.findByRole('button', { name: pt.library.clearFilters })
  act(() => button.focus())

  documents.push(entry('xyz'))
  await act(() => emit('library-changed'))

  await screen.findByRole('heading', { name: '1 resultado' })
  expect(await field()).toHaveFocus()
})

test('retrying a failed search shows it loading until the answer', async () => {
  let release: (() => void) | undefined
  let calls = 0
  const { user } = renderApp((query) => {
    if (!query.text) return matching(query)
    if (calls++ === 0) throw new Error('no')
    return new Promise((_, reject) => (release = () => reject(new Error('no'))))
  })
  await user.type(await field(), 'moby')

  await user.click(await screen.findByRole('button', { name: pt.document.stage.retry }))

  expect(screen.queryByText(pt.library.loadFailed)).not.toBeInTheDocument()
  expect(await field()).toHaveFocus()
  expect(await screen.findByText(pt.library.loading)).toBeInTheDocument()
  await act(async () => release?.())
  expect(await screen.findByText(pt.library.loadFailed)).toBeInTheDocument()
})

test('a language search before the library answers still finds the language', async () => {
  let listings = 0
  const book = entry('Iracema', { language: 'pt-BR' })
  const { user } = renderApp(({ text, languageNames }) => {
    // The first listing never answers.
    if (!text && listings++ === 0) return new Promise(() => {})
    const found = !text || languageNames?.pt?.includes(text)
    return { documents: found ? [book] : [], counts: COUNTS }
  })
  await chooseScope(user, pt.library.scope.language)

  await user.type(await field(), 'português')

  expect(await screen.findByRole('heading', { name: '1 resultado' })).toBeInTheDocument()
})
