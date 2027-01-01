import { act, fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { FilterCounts } from '@/lib/bindings/FilterCounts'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { LibraryQuery } from '@/lib/bindings/LibraryQuery'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// "Filtros" of the Home (Design/specs/04-home.md).
function entry(title: string, over: Partial<LibraryDocument> = {}): LibraryDocument {
  const empty = { path: [], section: null, author: null, subjects: [], language: null, documentDate: null, project: null, openedAt: null, progress: null }
  return { ...empty, id: title, name: `${title}.txt`, title, format: 'txt', size: 10, modifiedAt: 0, valid: true, protected: false, ...over }
}

const ALL = [entry('Dom Casmurro', { id: 'd-v3', author: 'Machado de Assis', openedAt: Date.now() }), entry('Moby-Dick', { author: 'Herman Melville' }), entry('Notas')]

const values = <T extends string>(...pairs: [T, number][]) => pairs.map(([value, count]) => ({ value, count }))

// As the core lists them: by value, not by frequency.
const COUNTS: FilterCounts = {
  authors: values(['', 1], ['Herman Melville', 1], ['Machado de Assis', 3]),
  subjects: values(['', 2]),
  languages: values(['', 1], ['en', 1], ['pt', 2], ['x1', 1]),
  formats: values(['txt', 3]),
  projects: values(['', 3]),
}

type Query = Partial<LibraryQuery>
type Answer = (query: Query) => { documents: LibraryDocument[]; counts?: FilterCounts }

const passes = (query: Query) => (document: LibraryDocument) =>
  (!query.authors || query.authors.includes(document.author ?? '')) && document.title.toLowerCase().includes((query.text ?? '').toLowerCase())

const matching: Answer = (query) => ({ documents: ALL.filter(passes(query)), counts: COUNTS })

function renderApp(answer: Answer = matching) {
  const calls = mockCommands(workspaceCommands({ query_library: (args) => answer((args as { query: Query }).query) }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const queries = () =>
    calls
      .filter(({ cmd }) => cmd === 'query_library')
      .map(({ args }) => (args as { query: Query }).query)
      .filter(({ text }) => text !== undefined)
  return { queries, user: userEvent.setup() }
}

type User = ReturnType<typeof userEvent.setup>

const field = () => screen.findByRole('searchbox', { name: pt.library.search })
const filters = () => screen.findByRole('group', { name: pt.library.filter.label })
const button = async (name: string) => within(await filters()).getByRole('button', { name: new RegExp(`^${name}`) })
const menu = (name: string) => screen.getByRole('dialog', { name })
const heading = (name: string) => screen.findByRole('heading', { name })
const lines = (name: string) => [...menu(name).querySelectorAll('label')].map((line) => line.textContent)
const grid = () => screen.getByRole('list', { name: /Todos os documentos|resultado/ })

async function open(user: User, name: string) {
  await screen.findByRole('list', { name: pt.library.all })
  await user.click(await button(name))
  return menu(name)
}

async function check(user: User, name: string, value: RegExp) {
  await user.click(within(menu(name)).getByRole('checkbox', { name: value }))
}

test('one value shows on the button and several show the count', async () => {
  const { user } = renderApp()
  await open(user, 'Autor')

  await check(user, 'Autor', /^Machado/)
  await user.keyboard('{Escape}')

  const one = await button('Autor: Machado de Assis')
  expect(one).toHaveTextContent(/^Machado de Assis$/)
  await user.click(one)
  await check(user, 'Autor', /^Herman/)
  await user.keyboard('{Escape}')
  expect(await button('Autor')).toHaveTextContent(/^Autor · 2$/)
})

test('the menu stays open while checking', async () => {
  const { user } = renderApp()
  await open(user, 'Autor')
  expect(lines('Autor')).toEqual(['Machado de Assis3', 'Herman Melville1', 'Sem autor1'])

  await check(user, 'Autor', /^Herman/)

  await heading('1 resultado')
  expect(within(menu('Autor')).getByRole('checkbox', { name: /^Herman/ })).toBeChecked()
  expect(screen.queryByRole('list', { name: pt.library.continueReading })).not.toBeInTheDocument()
})

test('more than eight values get a search field', async () => {
  const many = values<string>(...['Álvaro', 'Bia', 'Caio', 'Davi', 'Eva', 'Flora', 'Gil', 'Hugo', 'Íris'].map((name): [string, number] => [name, 1]))
  const { user } = renderApp(() => ({ documents: ALL, counts: { ...COUNTS, authors: many, subjects: many.slice(0, 8) } }))
  await open(user, 'Assunto')
  expect(within(menu('Assunto')).queryByRole('searchbox')).not.toBeInTheDocument()
  await user.keyboard('{Escape}')

  await user.click(await button('Autor'))
  await user.type(within(menu('Autor')).getByRole('searchbox', { name: 'Buscar em Autor' }), 'ALVA')

  expect(lines('Autor')).toEqual(['Álvaro1'])
  await user.type(within(menu('Autor')).getByRole('searchbox'), 'z')
  expect(within(menu('Autor')).getByText(pt.library.filter.noValue)).toBeInTheDocument()
})

test('a long menu adds values as it is scrolled', async () => {
  const many = values<string>(...Array.from({ length: 350 }, (_, at): [string, number] => [`Autor ${String(at + 1).padStart(3, '0')}`, 1]))
  const { user } = renderApp(() => ({ documents: ALL, counts: { ...COUNTS, authors: many } }))
  await open(user, 'Autor')
  expect(lines('Autor')).toHaveLength(100)
  const box = (name: string) => within(menu('Autor')).getByRole('checkbox', { name: new RegExp(`^${name}`) })

  act(() => box('Autor 100').focus())
  expect(lines('Autor')).toHaveLength(200)
  const list = box('Autor 001').closest('label')!.parentElement!
  Object.defineProperties(list, { scrollHeight: { value: 7600 }, clientHeight: { value: 300 } })
  fireEvent.scroll(list, { target: { scrollTop: 7200 } })
  expect(lines('Autor')).toHaveLength(300)
  await user.click(box('Autor 250'))
  expect(lines('Autor')).toHaveLength(300)
  expect(list.scrollTop).toBe(7200)

  await user.type(within(menu('Autor')).getByRole('searchbox'), 'autor')
  expect(lines('Autor')).toHaveLength(100)
  await user.type(within(menu('Autor')).getByRole('searchbox'), ' 340')
  expect(lines('Autor')).toEqual(['Autor 3401'])
  await user.keyboard('{Escape}')
  await user.click(await button('Autor'))
  expect(lines('Autor')).toHaveLength(100)
})

test('documents without a value have their own entry', async () => {
  const { queries, user } = renderApp()

  for (const [name, label] of [['Autor', 'Sem autor'], ['Assunto', 'Sem assunto'], ['Idioma', 'Sem idioma'], ['Projeto', 'Sem projeto']]) {
    await open(user, name)
    expect(within(menu(name)).getByRole('checkbox', { name: new RegExp(`^${label}`) })).toBeInTheDocument()
    await user.keyboard('{Escape}')
  }

  await user.click(await button('Autor'))
  await check(user, 'Autor', /^Sem autor/)
  await vi.waitFor(() => expect(queries()).toContainEqual({ text: '', scope: 'all', authors: [''] }))
})

test('languages show their names in the interface language', async () => {
  const { user } = renderApp()

  await open(user, 'Idioma')

  expect(lines('Idioma')).toEqual(['Português2', 'Inglês1', 'Sem idioma1', 'x11'])
})

test('clear removes text and filters but keeps the scope', async () => {
  const { queries, user } = renderApp()
  await user.click(await screen.findByRole('button', { name: /^Pesquisar em/ }))
  await user.click(await screen.findByRole('menuitemradio', { name: pt.library.scope.title }))
  expect(within(await filters()).queryByRole('button', { name: pt.library.filter.clear })).not.toBeInTheDocument()
  await user.type(await field(), 'moby')
  await user.click(await button('Autor'))
  await check(user, 'Autor', /^Herman/)
  await user.keyboard('{Escape}')

  await user.click(await button(pt.library.filter.clear))

  expect(await field()).toHaveValue('')
  expect(await field()).toHaveFocus()
  expect(await button('Autor')).toHaveTextContent(/^Autor$/)
  expect(screen.getByRole('heading', { name: pt.library.all, level: 2 })).toBeInTheDocument()
  await user.type(await field(), 'dom')
  await heading('1 resultado')
  expect(queries().at(-1)).toEqual({ text: 'dom', scope: 'title' })
})

test('the menu works with the keyboard', async () => {
  const { user } = renderApp()
  await user.type(await field(), 'o')
  await heading('3 resultados')
  const trigger = await button('Autor')
  act(() => trigger.focus())

  await user.keyboard('{Enter}')
  const boxes = () => within(menu('Autor')).getAllByRole('checkbox')
  await vi.waitFor(() => expect(boxes()[0]).toHaveFocus())
  await user.keyboard('{ArrowDown}')
  expect(boxes()[1]).toHaveFocus()
  await user.keyboard('{ArrowUp}')
  await user.tab()
  expect(boxes()[1]).toHaveFocus()
  await user.keyboard(' ')
  expect(boxes()[1]).toBeChecked()
  await user.keyboard('{Escape}')

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  expect(await button('Autor')).toHaveFocus()
  expect(await field()).toHaveValue('o')
})

test('the values chosen are sent with the text', async () => {
  const { queries, user } = renderApp()
  await user.type(await field(), 'o')
  await heading('3 resultados')
  await user.click(await button('Autor'))

  await check(user, 'Autor', /^Machado/)
  await check(user, 'Autor', /^Herman/)

  await vi.waitFor(() => expect(queries().at(-1)).toEqual({ text: 'o', scope: 'all', authors: ['Machado de Assis', 'Herman Melville'] }))
  await check(user, 'Autor', /^Machado/)
  await check(user, 'Autor', /^Herman/)
  await vi.waitFor(() => expect(queries().at(-1)).toEqual({ text: 'o', scope: 'all' }))
})

test('the counts of the menu follow the other filters', async () => {
  const narrowed = { ...COUNTS, authors: values(['Herman Melville', 1]) }
  let release = () => {}
  const { user } = renderApp((query) => {
    if (!query.formats) return matching(query)
    return new Promise<never>((resolve) => (release = () => resolve({ documents: [ALL[1]], counts: narrowed } as never))) as never
  })
  await open(user, 'Formato')
  await check(user, 'Formato', /^TXT/)
  await user.keyboard('{Escape}')

  await user.click(await button('Autor'))
  expect(lines('Autor')).toEqual(['Machado de Assis3', 'Herman Melville1', 'Sem autor1'])
  await act(async () => release())

  await vi.waitFor(() => expect(lines('Autor')).toEqual(['Herman Melville1']))
})

test('opening a document and coming back keeps the filters', async () => {
  const { user } = renderApp()
  await open(user, 'Autor')
  await check(user, 'Autor', /^Machado/)
  await user.keyboard('{Escape}')
  await heading('1 resultado')

  await user.click(within(grid()).getByRole('button', { name: /^Dom Casmurro/ }))
  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  expect(await button('Autor: Machado de Assis')).toBeInTheDocument()
  expect(await heading('1 resultado')).toBeInTheDocument()
})

test('all documents in the sidebar clears the filters', async () => {
  const { user } = renderApp()
  const row = await screen.findByRole('button', { name: new RegExp(`^${pt.library.all}`) })
  await open(user, 'Autor')
  await check(user, 'Autor', /^Machado/)
  await user.keyboard('{Escape}')
  expect(row).not.toHaveAttribute('aria-current')

  await user.click(row)

  expect(await button('Autor')).toHaveTextContent(/^Autor$/)
  expect(row).toHaveAttribute('aria-current', 'page')
  expect(within(grid()).getAllByRole('listitem')).toHaveLength(3)
})

test('the covers of the sidebar stay while filtering', async () => {
  const { user } = renderApp()
  const recent = () => screen.getByRole('button', { name: /^Trabalho v3/ })
  await screen.findByRole('list', { name: pt.library.all })
  const before = recent().innerHTML

  await open(user, 'Autor')
  await check(user, 'Autor', /^Herman/)
  await heading('1 resultado')

  expect(recent().innerHTML).toBe(before)
})

test('a value named like an object member opens the menu', async () => {
  const odd = values<string>(['__proto__', 1], ['constructor', 2])
  const { user } = renderApp(() => ({ documents: ALL, counts: { ...COUNTS, authors: odd, subjects: odd, projects: odd, languages: odd } }))

  for (const name of ['Autor', 'Assunto', 'Idioma', 'Projeto']) {
    await open(user, name)
    expect(lines(name)).toEqual(['constructor2', '__proto__1'])
    await user.keyboard('{Escape}')
  }
})

const nine = values<string>(...Array.from({ length: 9 }, (_, at): [string, number] => [`Autor ${at + 1}`, 1]))

test('the search of the menu stays while it has text', async () => {
  const { user } = renderApp((query) => ({ documents: ALL, counts: { ...COUNTS, authors: query.authors ? nine.slice(0, 2) : nine } }))
  await open(user, 'Autor')
  await user.type(within(menu('Autor')).getByRole('searchbox'), 'autor 1')

  await check(user, 'Autor', /^Autor 1/)

  await vi.waitFor(() => expect(within(menu('Autor')).queryByText('Autor 2')).not.toBeInTheDocument())
  expect(within(menu('Autor')).getByRole('searchbox')).toHaveValue('autor 1')
  await user.clear(within(menu('Autor')).getByRole('searchbox'))
  expect(within(menu('Autor')).queryByRole('searchbox')).not.toBeInTheDocument()
  expect(within(menu('Autor')).getByRole('checkbox', { name: /^Autor 1/ })).toHaveFocus()
})

test('unchecking a value that leaves keeps the focus in the menu', async () => {
  const without = COUNTS.authors.filter(({ value }) => value !== 'Herman Melville')
  const { user } = renderApp((query) => {
    if (!query.text) return matching(query)
    const authors = query.authors ? [...without, ...values(['Herman Melville', 0])] : without
    return { documents: [ALL[0]], counts: { ...COUNTS, authors } }
  })
  await open(user, 'Autor')
  await check(user, 'Autor', /^Herman/)
  await user.keyboard('{Escape}')
  await user.type(await field(), 'dom')
  await heading('1 resultado')
  await user.click(await button('Autor'))
  await vi.waitFor(() => expect(lines('Autor')).toContain('Herman Melville0'))

  await check(user, 'Autor', /^Herman/)

  await vi.waitFor(() => expect(lines('Autor')).toEqual(['Machado de Assis3', 'Sem autor1']))
  const box = (name: RegExp) => within(menu('Autor')).getByRole('checkbox', { name })
  expect(box(/^Sem autor/)).toHaveFocus()
  await user.keyboard('{ArrowUp}')
  expect(box(/^Machado/)).toHaveFocus()
})

test('the panel takes the focus when the only value of the menu leaves', async () => {
  const { user } = renderApp((query) => {
    if (!query.text) return matching(query)
    return { documents: [ALL[0]], counts: { ...COUNTS, authors: query.authors ? values(['Herman Melville', 0]) : [] } }
  })
  await open(user, 'Autor')
  await check(user, 'Autor', /^Herman/)
  await user.keyboard('{Escape}')
  await user.type(await field(), 'dom')
  await heading('1 resultado')
  await user.click(await button('Autor'))
  await vi.waitFor(() => expect(lines('Autor')).toEqual(['Herman Melville0']))

  await check(user, 'Autor', /^Herman/)

  await vi.waitFor(() => expect(lines('Autor')).toEqual([]))
  expect(menu('Autor')).toHaveFocus()
})

test('the menu says when the library is loading or could not be listed', async () => {
  let fail = () => {}
  const { user } = renderApp(() => new Promise<never>((_, reject) => (fail = () => reject(new Error('io')))) as never)
  await user.click(await button('Autor'))
  expect(within(menu('Autor')).getByText(pt.library.loading)).toBeInTheDocument()

  await act(async () => fail())

  expect(await within(menu('Autor')).findByText(pt.library.loadFailed)).toBeInTheDocument()
})

type OsInternals = { __TAURI_OS_PLUGIN_INTERNALS__?: { platform: string } }
const onAndroid = () => ((window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__ = { platform: 'android' })
afterEach(() => {
  delete (window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__
})

test('on a wide android an open menu does not bring up the keyboard', async () => {
  onAndroid()
  const { user } = renderApp(() => ({ documents: ALL, counts: { ...COUNTS, authors: nine } }))

  await open(user, 'Autor')

  await vi.waitFor(() => expect(menu('Autor')).toHaveFocus())
})

test('clearing on android leaves the text field alone', async () => {
  onAndroid()
  const { user } = renderApp()
  await user.type(await field(), 'o')
  await heading('3 resultados')

  await user.click(await button(pt.library.filter.clear))

  expect(await filters()).toHaveFocus()
  await user.type(await field(), 'zzqx')
  await user.click(await screen.findByRole('button', { name: pt.library.clearFilters }))
  expect(await filters()).toHaveFocus()
  expect(await field()).toHaveValue('')
})

const others = ['Ana', 'Bia', 'Caio', 'Davi', 'Eva', 'Gil']
const leaving = ['Xavier', 'Yara', 'Zeca']
const counted = (names: string[], count: number) => values<string>(...names.map((name): [string, number] => [name, count]))

// With a text, the chosen authors have no document: each leaves once unchecked.
const emptied: Answer = ({ text, authors }) => {
  if (!text) return { documents: ALL, counts: { ...COUNTS, authors: counted([...others, ...leaving], 1) } }
  return { documents: ALL, counts: { ...COUNTS, authors: [...counted(others, 1), ...counted(authors ?? [], 0)] } }
}

async function openEmptied(user: User, names: string[]) {
  await open(user, 'Autor')
  for (const name of names) await check(user, 'Autor', new RegExp(`^${name}`))
  await user.keyboard('{Escape}')
  await user.type(await field(), 'dom')
  await user.click(await button('Autor'))
  await vi.waitFor(() => expect(lines('Autor')).toContain(`${names[0]}0`))
}

test('the row that takes the place keeps the focus when the search leaves too', async () => {
  const { user } = renderApp(emptied)
  await openEmptied(user, leaving)

  await check(user, 'Autor', /^Xavier/)

  await vi.waitFor(() => expect(within(menu('Autor')).queryByRole('searchbox')).not.toBeInTheDocument())
  expect(within(menu('Autor')).getByRole('checkbox', { name: /^Yara/ })).toHaveFocus()
})

test('on android the last row that leaves does not hand the focus to the search', async () => {
  onAndroid()
  const { user } = renderApp(emptied)
  await openEmptied(user, leaving)
  await user.type(within(menu('Autor')).getByRole('searchbox'), 'xav')

  await check(user, 'Autor', /^Xavier/)

  await vi.waitFor(() => expect(lines('Autor')).toEqual([]))
  expect(menu('Autor')).toHaveFocus()
})

test('a search that answered with no value says so while the library loads', async () => {
  const none: FilterCounts = { authors: [], subjects: [], languages: [], formats: [], projects: [] }
  const { user } = renderApp(({ text }) => (text ? { documents: [], counts: none } : (new Promise<never>(() => {}) as never)))
  await user.type(await field(), 'zz')
  await heading('0 resultados')

  await user.click(await button('Autor'))

  expect(within(menu('Autor')).getByText(pt.library.filter.noValue)).toBeInTheDocument()
})

test('retrying a search on android leaves the text field alone', async () => {
  onAndroid()
  const { user } = renderApp((query) => (query.text ? (Promise.reject(new Error('io')) as never) : matching(query)))
  await user.type(await field(), 'moby')

  await user.click(await screen.findByRole('button', { name: pt.document.stage.retry }))

  expect(await filters()).toHaveFocus()
})
