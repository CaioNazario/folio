import { act, fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, stubIntersection } from '@/test-utils'
import { App } from './App'
import { DAY, workspaceCommands } from './fixtures'

// "Continuar lendo" of the Home (Design/specs/04-home.md).
function entry(title: string, over: Partial<LibraryDocument> = {}): LibraryDocument {
  const base = { id: title, name: `${title}.txt`, title, format: 'txt' as const, valid: true, protected: false, size: 1, modifiedAt: 0 }
  const empty = { path: [], section: null, author: null, subjects: [], language: null, documentDate: null, project: null, openedAt: null, progress: null }
  return { ...base, ...empty, ...over }
}

const opened = (title: string, days: number, over: Partial<LibraryDocument> = {}) => entry(title, { openedAt: Date.now() - days * DAY, ...over })

function renderApp(...documents: LibraryDocument[]) {
  const calls = mockCommands(workspaceCommands({ query_library: () => ({ documents }) }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  return { calls, user: userEvent.setup() }
}

beforeEach(() => {
  // The covers of the books are not asked for: nothing comes near the view.
  stubIntersection(false)
  // Noon, so that a whole number of days ago is that many calendar days.
  vi.useFakeTimers({ toFake: ['Date'], now: new Date(2026, 2, 20, 12, 0) })
})
afterEach(() => void vi.useRealTimers())

const cards = async () => within(await screen.findByRole('list', { name: pt.library.continueReading })).getAllByRole('button')

test('shows the last three opened documents with progress and time', async () => {
  const { calls, user } = renderApp(
    opened('Quarto', 9),
    opened('Trabalho', 2, { progress: 0.62 }),
    entry('Nunca aberto'),
    opened('Dom Casmurro', 0, { progress: 0.34, author: 'Machado de Assis', id: 'd-v3' }),
    opened('Moby-Dick', 6, { progress: 0.12 }),
  )

  const [first, second, third, ...rest] = await cards()

  expect(rest).toEqual([])
  expect(first).toHaveAccessibleName(/^Dom Casmurro/)
  expect(first).toHaveTextContent('Machado de Assis')
  expect(first).toHaveTextContent('34% · hoje')
  expect(second).toHaveTextContent('TrabalhoSem autor62% · há 2 dias')
  expect(third).toHaveTextContent('Moby-DickSem autor12% · há 6 dias')
  await user.click(first)
  expect(calls).toContainEqual({ cmd: 'open_document', args: expect.objectContaining({ id: 'd-v3' }) })
})

test('without progress the card shows only the time', async () => {
  renderApp(opened('Notas', 1))

  const [card] = await cards()

  expect(card).toHaveTextContent(/^NotasSem autorontem$/)
})

test('the section is not there without recents', async () => {
  renderApp(entry('Nunca aberto'))

  await screen.findByRole('list', { name: pt.library.all })

  expect(screen.queryByRole('heading', { name: pt.library.continueReading })).not.toBeInTheDocument()
  expect(screen.queryByRole('list', { name: pt.library.continueReading })).not.toBeInTheDocument()
})

const LATE = new Date(2026, 2, 20, 23, 59)

// Opened at 23h, seen a minute before midnight.
async function lateCard() {
  vi.useFakeTimers({ toFake: ['Date', 'setTimeout', 'clearTimeout'], shouldAdvanceTime: true, now: LATE })
  renderApp(entry('Notas', { openedAt: new Date(2026, 2, 20, 23, 0).getTime() }))
  const [card] = await cards()
  expect(card).toHaveTextContent(/hoje$/)
  return card
}

test('a card says yesterday after midnight', async () => {
  const card = await lateCard()

  await act(() => vi.advanceTimersByTimeAsync(61_000))

  expect(card).toHaveTextContent(/ontem$/)
})

// A timer is late after the machine sleeps: coming back to the window tells too.
test.each([
  ['focus', () => window.dispatchEvent(new Event('focus'))],
  ['visibilitychange', () => document.dispatchEvent(new Event('visibilitychange'))],
])('a card says yesterday after midnight, on %s', async (_, comeBack) => {
  const card = await lateCard()

  vi.setSystemTime(new Date(2026, 2, 21, 8, 0))
  act(() => void comeBack())

  expect(card).toHaveTextContent(/ontem$/)
})

test('an unfinished document never shows 100%', async () => {
  renderApp(opened('Quase', 0, { progress: 0.995 }), opened('Fim', 1, { progress: 1 }))

  const [almost, done] = await cards()
  const grid = within(screen.getByRole('list', { name: pt.library.all }))

  expect(almost).toHaveTextContent('99% · hoje')
  expect(done).toHaveTextContent('100% · ontem')
  expect(grid.getByRole('button', { name: /^Quase/ })).toHaveTextContent('· 99%')
  expect(grid.getByRole('button', { name: /^Fim/ })).toHaveTextContent('· 100%')
})

test('the right click on a card opens the menu of the document', async () => {
  const { user } = renderApp(opened('Notas', 0))
  const menuOf = async (target: HTMLElement) => {
    fireEvent.contextMenu(target)
    const items = within(await screen.findByRole('menu')).getAllByRole('menuitem')
    const names = items.map((item) => item.textContent)
    await user.keyboard('{Escape}')
    return names
  }

  const [card] = await cards()
  const fromCard = await menuOf(card)
  const grid = within(screen.getByRole('list', { name: pt.library.all }))

  expect(fromCard).toEqual(await menuOf(grid.getByRole('button', { name: /^Notas/ })))
})
