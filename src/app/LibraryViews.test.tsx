import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { Preferences } from '@/lib/bindings/Preferences'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, stubIntersection } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// Grid, list and order of the library (Design/specs/04-home.md).
function entry(title: string, over: Partial<LibraryDocument> = {}): LibraryDocument {
  const base = { id: title, name: `${title}.txt`, title, format: 'txt' as const, valid: true, protected: false, size: 1, modifiedAt: Date.UTC(2024, 5, 1) }
  const empty = { path: [], section: null, author: null, subjects: [], language: null, documentDate: null, project: null, openedAt: null, progress: null }
  return { ...empty, ...base, ...over }
}

const DOM = entry('Dom Casmurro', { format: 'epub', author: 'Machado de Assis', subjects: ['Romance', 'Realismo'], documentDate: Date.UTC(1899, 0, 1), progress: 0.34 })
const WORK = entry('Trabalho v3', { id: 'd-v3', name: 'Trabalho v3.txt', modifiedAt: Date.UTC(2024, 4, 1) })

function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}, preferences: Preferences = DEFAULT_PREFERENCES) {
  const calls = mockCommands(workspaceCommands({ query_library: () => ({ documents: [WORK, DOM] }), ...overrides }))
  render(<App preferences={preferences} />)
  return { calls, user: userEvent.setup() }
}

// The covers of the books are not asked for: nothing comes near the view.
beforeEach(() => void stubIntersection(false))

const main = () => within(screen.getByRole('main'))
const grid = async () => within(await screen.findByRole('main')).findByRole('list', { name: pt.library.all })
const titles = async () => within(await grid()).getAllByRole('listitem').map((item) => item.querySelector('button span.truncate, button b')?.textContent)
const toList = async (user: ReturnType<typeof userEvent.setup>) => user.click(await screen.findByRole('button', { name: pt.library.showAsList }))

const sortButton = (order: string) => pt.library.sortedBy.replace('{{order}}', order)

async function sortBy(user: ReturnType<typeof userEvent.setup>, from: string, to: string) {
  await user.click(await screen.findByRole('button', { name: sortButton(from) }))
  await user.click(screen.getByRole('menuitemradio', { name: to }))
}

test('the list shows subjects, format and year', async () => {
  const { user } = renderApp()
  await grid()

  await toList(user)

  const row = within(await grid()).getByRole('button', { name: /^Dom Casmurro/ })
  expect(row).toHaveTextContent('Machado de Assis')
  expect(row).toHaveTextContent('Romance, Realismo')
  expect(row).toHaveTextContent('epub · 1899')
  expect(row).not.toHaveTextContent('34%')
  expect(main().getByRole('button', { name: pt.library.showAsGrid })).toBeInTheDocument()
  expect(main().getByRole('button', { name: pt.library.moreActions.replace('{{name}}', 'Dom Casmurro') })).toBeInTheDocument()
})

test('grid or list is remembered after reopening', async () => {
  let stored = DEFAULT_PREFERENCES
  const save = {
    set_library_view: (args: unknown) => {
      stored = { ...stored, library_view: (args as { view: 'list' }).view }
    },
  }
  const first = renderApp(save)
  await toList(first.user)
  expect(first.calls).toContainEqual({ cmd: 'set_library_view', args: { view: 'list' } })
  cleanup()

  renderApp(save, stored)

  expect(await screen.findByRole('button', { name: pt.library.showAsGrid })).toBeInTheDocument()
})

test('a failure to keep the view warns and shows the view anyway', async () => {
  const { user } = renderApp({
    set_library_view: () => {
      throw { kind: 'NoWorkspaceOpen' }
    },
  })

  await toList(user)

  expect(await screen.findByText(pt.errors.NoWorkspaceOpen)).toBeInTheDocument()
  expect(main().getByRole('button', { name: pt.library.showAsGrid })).toBeInTheDocument()
})

test('the chosen order is marked and stays after opening a document', async () => {
  const { user } = renderApp()
  await grid()
  expect(await titles()).toEqual(['Dom Casmurro', 'Trabalho v3'])

  await sortBy(user, pt.library.sort.recents, pt.library.sort.author)
  await sortBy(user, pt.library.sort.author, pt.library.sort.year)
  expect(await titles()).toEqual(['Trabalho v3', 'Dom Casmurro'])
  await user.click(within(screen.getByRole('complementary')).getByRole('button', { name: 'Trabalho v3.txt' }))
  expect(await screen.findByText('Conteúdo do trabalho')).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  expect(await titles()).toEqual(['Trabalho v3', 'Dom Casmurro'])
  await user.click(main().getByRole('button', { name: sortButton(pt.library.sort.year) }))
  expect(screen.getByRole('menuitemradio', { name: pt.library.sort.year })).toBeChecked()
})

test('opening a document from the list and coming back keeps the scroll', async () => {
  const many = [WORK, ...Array.from({ length: 4999 }, (_, index) => entry(`doc-${index + 1}`))]
  const { user } = renderApp({ query_library: () => ({ documents: many }) }, { ...DEFAULT_PREFERENCES, library_view: 'list' })
  const scroller = async () => (await grid()).closest<HTMLElement>('[data-scroller]')!
  expect(within(await grid()).getAllByRole('listitem').length).toBeLessThan(40)
  ;(await scroller()).scrollTop = 120
  fireEvent.scroll(await scroller())

  await user.click(within(screen.getByRole('complementary')).getByRole('button', { name: 'Trabalho v3.txt' }))
  expect(await screen.findByText('Conteúdo do trabalho')).toBeInTheDocument()
  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  expect((await scroller()).scrollTop).toBe(120)
})

test('a document with an impossible date is listed without a year', async () => {
  // Past what a Date holds, as a file system can give (8.64e15 ms).
  const changed = entry('Mudado', { modifiedAt: 9e15 })
  const declared = entry('Datado', { documentDate: 9e15 })
  const { user } = renderApp({ query_library: () => ({ documents: [changed, declared] }) })
  const shown = async () => within(await grid()).getAllByRole('button', { name: /^(Mudado|Datado)/ }).map((item) => item.textContent)

  expect(await shown()).toEqual(['MudadoSem autortxt', 'DatadoSem autortxt'])
  await toList(user)

  expect(await shown()).toEqual(['MudadoSem autortxt', 'DatadoSem autortxt'])
})
