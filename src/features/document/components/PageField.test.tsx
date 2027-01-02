import { act, fireEvent, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeAll, beforeEach, expect, test, vi } from 'vitest'
import { DrawerContext } from '@/components/ui/drawer-context'
import { pt } from '@/lib/i18n/pt'
import type { PagedEvents, PagedStart } from '../paged/types'
import type { DocumentActions, OpenDocument, StageContent } from '../types'
import { useReaderState } from '../useReaderState'
import { DocumentView } from './DocumentView'

// docx-preview does not run in jsdom: the engine is replaced, and each test
// plays what it would report.
const engine = vi.hoisted(() => ({
  events: null as PagedEvents | null,
  session: { turn: vi.fn(), goTo: vi.fn(), setZoom: vi.fn(), setWholePage: vi.fn(), close: vi.fn() },
}))

beforeAll(() => import('./DocxDisplay'))

vi.mock('../docx/docxEngine', () => ({
  openDocx: (_container: HTMLElement, _bytes: ArrayBuffer, _start: PagedStart, events: PagedEvents) => {
    engine.events = events
    return engine.session
  },
}))

beforeEach(() => {
  engine.events = null
  vi.clearAllMocks()
})

const DOC: OpenDocument = {
  id: 'd-docx',
  name: 'Trabalho.docx',
  format: 'docx',
  folders: [],
  derived: false,
  conversions: [],
  valid: true,
  protected: false,
  position: null,
}

const DOCX: StageContent = { status: 'docx', bytes: new ArrayBuffer(8) }

function View({ leave }: { leave: () => void }) {
  const reader = useReaderState()
  const actions = { onBack: leave } as DocumentActions
  return (
    <>
      <aside>
        <button type="button">Outro documento</button>
      </aside>
      <a href="#capitulo">Elo</a>
      <DocumentView document={DOC} content={DOCX} reader={{ ...reader, exitFullscreen: leave }} actions={actions} />
    </>
  )
}

const field = () => screen.getByRole('textbox', { name: pt.document.page })

// Renders the view on page 2 of 35; `leave` hears any way out of the document.
async function renderOnPage() {
  const leave = vi.fn()
  render(<View leave={leave} />)
  await waitFor(() => expect(engine.events).not.toBeNull())
  const events = engine.events as PagedEvents
  expect(screen.queryByRole('textbox', { name: pt.document.page })).not.toBeInTheDocument()
  act(() => events.onPages({ current: 2, total: 35 }))
  return { events, leave, user: userEvent.setup() }
}

test('typing a page goes to it', async () => {
  const { user } = await renderOnPage()
  await user.clear(field())
  await user.type(field(), '12{Enter}')
  expect(engine.session.goTo.mock.calls).toEqual([[12]])

  await user.clear(field())
  await user.type(field(), '35')
  await user.tab()
  expect(engine.session.goTo.mock.calls).toEqual([[12], [35]])
})

test.each(['', '0', '36', 'abc', '1.5', '-1'])('an invalid page goes back to the current one: %j', async (typed) => {
  const { user } = await renderOnPage()
  await user.clear(field())
  if (typed) await user.type(field(), typed)
  await user.keyboard('{Enter}')

  expect(field()).toHaveValue('2')
  expect(engine.session.goTo).not.toHaveBeenCalled()
})

test('Escape in the page field gives up the typing and nothing else', async () => {
  const { user, leave } = await renderOnPage()
  const heard = vi.fn((event: KeyboardEvent) => event.key)
  document.addEventListener('keydown', heard)
  await user.clear(field())
  await user.type(field(), '12{Escape}')
  document.removeEventListener('keydown', heard)

  expect(field()).toHaveValue('2')
  expect(heard.mock.results.map(({ value }) => value)).not.toContain('Escape')
  await user.tab()
  expect(engine.session.goTo).not.toHaveBeenCalled()
  expect(leave).not.toHaveBeenCalled()
})

test('the page field follows the scroll but not while typing', async () => {
  const { user, events } = await renderOnPage()
  await user.click(field())
  act(() => events.onPages({ current: 3, total: 35 }))
  expect(field()).toHaveValue('3')

  await user.clear(field())
  await user.type(field(), '1')
  act(() => events.onPages({ current: 4, total: 35 }))
  expect(field()).toHaveValue('1')

  await user.keyboard('{Escape}')
  expect(field()).toHaveValue('4')
})

test('the reader shortcuts work right after going to a page', async () => {
  const { user } = await renderOnPage()
  await user.clear(field())
  await user.type(field(), '12{Enter}')
  await user.keyboard('{PageDown}')

  expect(field()).not.toHaveFocus()
  expect(engine.session.turn.mock.calls).toEqual([['next']])
  expect(engine.session.goTo.mock.calls).toEqual([[12]])
})

test('a page that changes under the focused field stays selected', async () => {
  const { user, events } = await renderOnPage()
  await user.click(field())
  act(() => events.onPages({ current: 3, total: 35 }))
  await user.keyboard('7')

  expect(field()).toHaveValue('7')
})

test('leaving the document with a half typed page keeps the place', async () => {
  const { user, leave } = await renderOnPage()
  for (const name of [pt.document.back, 'Outro documento']) {
    await user.clear(field())
    await user.type(field(), '1')
    await user.click(screen.getByRole('button', { name }))
    expect(field()).toHaveValue('2')
  }
  // The window losing the focus: the field is still the active element.
  await user.clear(field())
  await user.type(field(), '1')
  fireEvent.blur(field())

  expect(field()).toHaveValue('2')
  expect(engine.session.goTo).not.toHaveBeenCalled()
  expect(leave).toHaveBeenCalledOnce()
})

test('a click on the document goes to the typed page', async () => {
  const { user } = await renderOnPage()
  await user.clear(field())
  await user.type(field(), '12')
  await user.click(screen.getByRole('region', { name: pt.document.stage.label }))

  expect(engine.session.goTo.mock.calls).toEqual([[12]])
})

test('in the drawer layout the name of the field keeps the total', async () => {
  const leave = vi.fn()
  render(
    <DrawerContext value={{ enabled: true, open: false, show: vi.fn(), close: vi.fn() }}>
      <View leave={leave} />
    </DrawerContext>,
  )
  await waitFor(() => expect(engine.events).not.toBeNull())
  act(() => engine.events?.onPages({ current: 2, total: 35 }))

  expect(screen.getByRole('textbox', { name: 'Página, de 35' })).toHaveValue('2')
})

test('a click out of the document before does not discard what is typed after', async () => {
  const { user } = await renderOnPage()
  await user.click(screen.getByRole('button', { name: 'Outro documento' }))
  act(() => field().focus())
  await user.keyboard('{Control>}a{/Control}12{Enter}')

  expect(engine.session.goTo.mock.calls).toEqual([[12]])
})

test('a click on a link of a document discards what was typed', async () => {
  const { user } = await renderOnPage()
  await user.clear(field())
  await user.type(field(), '12')
  await user.click(screen.getByRole('link', { name: 'Elo' }))

  expect(field()).toHaveValue('2')
  expect(engine.session.goTo).not.toHaveBeenCalled()
})
