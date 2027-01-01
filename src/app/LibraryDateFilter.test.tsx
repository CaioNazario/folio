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

// "Data", of the filters of the Home (Design/specs/04-home.md, "Filtros").
const EMPTY = { path: [], section: null, author: null, subjects: [], language: null, documentDate: null, project: null, openedAt: null, progress: null }

const NOTES: LibraryDocument = { ...EMPTY, id: 'Notas', name: 'Notas.txt', title: 'Notas', format: 'txt', size: 10, modifiedAt: 0, valid: true, protected: false }

type Query = Partial<LibraryQuery>

function renderApp() {
  const calls = mockCommands(workspaceCommands({ query_library: () => ({ documents: [NOTES] }) }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const queries = () =>
    calls
      .filter(({ cmd }) => cmd === 'query_library')
      .map(({ args }) => (args as { query?: Query } | undefined)?.query ?? {})
      .filter(({ text }) => text !== undefined)
  return { queries, user: userEvent.setup() }
}

type User = ReturnType<typeof userEvent.setup>

const filters = () => screen.findByRole('group', { name: pt.library.filter.label })
const button = async (name: string) => within(await filters()).getByRole('button', { name: new RegExp(`^${name}`) })
const menu = () => screen.getByRole('dialog', { name: 'Data' })
const period = (name: string) => within(menu()).getByRole('radio', { name })
const year = (name: 'Do ano' | 'Até o ano') => within(menu()).getByRole('textbox', { name })
const results = () => screen.findByRole('heading', { name: '1 resultado' })
const pause = () => act(() => new Promise((resolve) => setTimeout(resolve, 250)))

afterEach(() => void vi.useRealTimers())

async function open(user: User) {
  await screen.findByRole('list', { name: pt.library.all })
  await user.click(await button('Data'))
}

test('a period and a year range combine', async () => {
  const { user, queries } = renderApp()
  await open(user)

  await user.click(period('Últimos 7 dias'))
  await user.type(year('Do ano'), '2010')
  await user.type(year('Até o ano'), '2020')
  await pause()

  expect(queries().at(-1)).toMatchObject({ modified: 'last7Days', yearFrom: 2010, yearTo: 2020 })
  expect(period('Últimos 7 dias')).toBeChecked()
})

test('an empty end leaves the range open', async () => {
  const { user, queries } = renderApp()
  await open(user)

  await user.type(year('Do ano'), '2010')
  await results()
  expect(queries().at(-1)).toMatchObject({ yearFrom: 2010 })
  expect(queries().at(-1)).not.toHaveProperty('yearTo')
  expect(queries().at(-1)).not.toHaveProperty('modified')

  await user.clear(year('Do ano'))
  await user.type(year('Até o ano'), '2020')
  await pause()
  expect(queries().at(-1)).toMatchObject({ yearTo: 2020 })
  expect(queries().at(-1)).not.toHaveProperty('yearFrom')
})

test('a year that is not a number is ignored', async () => {
  const { user, queries } = renderApp()
  await open(user)

  await user.type(year('Do ano'), 'abcd')
  await pause()

  expect(year('Do ano')).toHaveValue('abcd')
  expect(queries()).toEqual([])
  await user.keyboard('{Escape}')
  expect(await button('Data')).toHaveTextContent(/^Data$/)
  expect(screen.queryByRole('button', { name: pt.library.filter.clear })).not.toBeInTheDocument()
})

test('the button shows the chosen period or years', async () => {
  const { user } = renderApp()
  await open(user)
  // Read by text: on the desktop the menu does not hide the button.
  const says = (text: string) => screen.getByText(text, { selector: 'button span' })

  await user.click(period('Últimos 7 dias'))
  expect(says('Últimos 7 dias')).toBeInTheDocument()
  await user.type(year('Do ano'), '2010')
  expect(says('Data · 2')).toBeInTheDocument()
  await user.click(period('Qualquer data'))
  expect(says('Desde 2010')).toBeInTheDocument()
  await user.type(year('Até o ano'), '2020')
  expect(says('2010–2020')).toBeInTheDocument()
  await user.clear(year('Do ano'))
  expect(says('Até 2020')).toBeInTheDocument()
  await user.type(year('Do ano'), '2020')
  expect(says('2020')).toBeInTheDocument()
})

test('an unfinished year does not filter', async () => {
  const { user, queries } = renderApp()
  await open(user)

  await user.type(year('Do ano'), '201')
  await pause()
  expect(queries()).toEqual([])
  expect(screen.getByText('Data', { selector: 'button span' })).toBeInTheDocument()

  await user.type(year('Do ano'), '0')
  await results()
  expect(queries().map(({ yearFrom }) => yearFrom)).toEqual([2010])
})

test('clear empties the years', async () => {
  const { user } = renderApp()
  await open(user)
  await user.click(period('Este ano'))
  await user.type(year('Do ano'), '2010')
  await user.type(year('Até o ano'), 'x')
  await user.keyboard('{Escape}')

  await user.click(await screen.findByRole('button', { name: pt.library.filter.clear }))

  await user.click(await button('Data'))
  expect(year('Do ano')).toHaveValue('')
  expect(year('Até o ano')).toHaveValue('')
  expect(period('Qualquer data')).toBeChecked()
})

test('opening a document and coming back keeps the dates', async () => {
  const { user } = renderApp()
  await open(user)
  await user.click(period('Anos anteriores'))
  await user.type(year('Do ano'), '2010')
  await results()
  await user.keyboard('{Escape}')

  await user.click(within(screen.getByRole('list', { name: '1 resultado' })).getByRole('button', { name: /^Notas/ }))
  await user.click(await screen.findByRole('button', { name: pt.sidebar.home }))

  await user.click(await button('Data'))
  expect(period('Anos anteriores')).toBeChecked()
  expect(year('Do ano')).toHaveValue('2010')
})

test('Tab goes round the menu through the chosen period', async () => {
  const { user } = renderApp()
  await open(user)
  await user.click(period('Este ano'))

  await user.tab({ shift: true })
  expect(year('Até o ano')).toHaveFocus()
  await user.tab()
  expect(period('Este ano')).toHaveFocus()
  await user.tab()
  expect(year('Do ano')).toHaveFocus()
})

test('a held arrow does not change the period', async () => {
  const { user } = renderApp()
  await open(user)
  act(() => year('Do ano').focus())

  fireEvent.keyDown(year('Do ano'), { key: 'ArrowUp', repeat: true })
  expect(year('Do ano')).toHaveFocus()
  act(() => period('Qualquer data').focus())
  // false: the browser's move among the radios is held back.
  expect(fireEvent.keyDown(period('Qualquer data'), { key: 'ArrowUp', repeat: true })).toBe(false)
  expect(period('Qualquer data')).toBeChecked()
})

test('down from the last period goes to the first year', async () => {
  const { user } = renderApp()
  await open(user)
  await user.click(period('Anos anteriores'))

  await user.keyboard('{ArrowDown}')

  expect(year('Do ano')).toHaveFocus()
  expect(period('Anos anteriores')).toBeChecked()
})

test('a period is asked again when the day changes', async () => {
  vi.useFakeTimers({ toFake: ['Date', 'setTimeout', 'clearTimeout'], shouldAdvanceTime: true, now: new Date(2026, 11, 31, 23, 59) })
  const { user, queries } = renderApp()
  await open(user)
  await user.click(period('Este ano'))
  await results()
  expect(queries()).toHaveLength(1)

  await act(() => vi.advanceTimersByTimeAsync(61_000))

  expect(queries()).toHaveLength(2)
  expect(queries()[1]).toEqual(queries()[0])
})

test('a year pasted with spaces keeps its four digits', async () => {
  const { user, queries } = renderApp()
  await open(user)
  await user.click(year('Do ano'))

  await user.paste(' 2010')

  expect(year('Do ano')).toHaveValue('2010')
  await results()
  expect(queries().at(-1)).toMatchObject({ yearFrom: 2010 })
})

test('a paste replaces the year with its first four characters', async () => {
  const { user } = renderApp()
  await open(user)
  await user.type(year('Do ano'), '2010')

  await user.paste('2015-06')

  expect(year('Do ano')).toHaveValue('2015')
})

test('a year starting with zero is not a year', async () => {
  const { user, queries } = renderApp()
  await open(user)

  await user.type(year('Do ano'), '0201')
  await pause()

  expect(screen.getByText('Data', { selector: 'button span' })).toBeInTheDocument()
  expect(queries()).toEqual([])
})
