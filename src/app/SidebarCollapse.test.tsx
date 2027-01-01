import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// The collapsed sidebar and the narrow window (Design/specs/02-layout.md, "Recolher a sidebar").

// A window whose width can cross 860px; every other media query stays off.
function fakeWindowWidth(width: number) {
  const listeners = new Set<() => void>()
  const off = { matches: false, addEventListener: () => {}, removeEventListener: () => {} }
  const narrow = { matches: width <= 860, addEventListener: (_: string, fn: () => void) => listeners.add(fn), removeEventListener: (_: string, fn: () => void) => listeners.delete(fn) }
  vi.stubGlobal('matchMedia', (query: string) => (query === '(max-width: 860px)' ? narrow : off))
  return (next: number) =>
    act(() => {
      narrow.matches = next <= 860
      listeners.forEach((listener) => listener())
    })
}

type OsInternals = { __TAURI_OS_PLUGIN_INTERNALS__?: { platform: string } }

// A phone: the drawer layout of Android.
function asAndroid() {
  ;(window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__ = { platform: 'android' }
  Object.defineProperty(window, 'innerWidth', { configurable: true, value: 393 })
}

afterEach(() => {
  vi.unstubAllGlobals()
  delete (window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__
  Object.defineProperty(window, 'innerWidth', { configurable: true, value: 1024 })
})

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  mockCommands(workspaceCommands(overrides))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByRole('button', { name: pt.shell.collapseSidebar, hidden: true })
  return userEvent.setup()
}

const sidebar = () => screen.queryByRole('complementary', { name: pt.shell.sidebar })
const main = () => within(screen.getByRole('main'))
const showButtons = () => screen.queryAllByRole('button', { name: pt.shell.expandSidebar })
const collapse = (user: ReturnType<typeof userEvent.setup>) => user.click(screen.getByRole('button', { name: pt.shell.collapseSidebar }))
const tree = () => within(within(sidebar()!).getByRole('region', { name: pt.sidebar.projects }))

test('collapsed sidebar leaves no strip and comes back with the same open folders', async () => {
  const user = await renderApp()
  await user.click(await tree().findByRole('button', { name: 'Faculdade' }))
  await tree().findByText('Trabalho v3.txt')

  await collapse(user)
  expect(sidebar()).toBeNull()
  expect(showButtons()).toHaveLength(1)
  await user.click(main().getByRole('button', { name: pt.shell.expandSidebar }))

  expect(tree().getByRole('button', { name: 'Faculdade' })).toHaveAttribute('aria-expanded', 'true')
  expect(tree().getByText('Trabalho v3.txt')).toBeInTheDocument()
  expect(showButtons()).toHaveLength(0)
})

const nav = (name: string) => within(sidebar()!).getByRole('button', { name })
const toggleButton = () => main().queryByRole('button', { name: pt.shell.toggleSidebar })

async function goTo(user: ReturnType<typeof userEvent.setup>, row: string, heading: string) {
  await user.click(screen.getByRole('button', { name: pt.shell.expandSidebar }))
  await user.click(nav(row))
  await main().findByRole('heading', { name: heading })
  expect(showButtons()).toHaveLength(0)
  await collapse(user)
}

test('the show button is on the home, the inbox, the trash and the document', async () => {
  const user = await renderApp()
  expect(showButtons()).toHaveLength(0)
  await collapse(user)
  expect(showButtons()).toHaveLength(1)

  await goTo(user, pt.sidebar.inbox, pt.inbox.title)
  expect(showButtons()).toHaveLength(1)
  await goTo(user, pt.sidebar.trash, pt.trash.title)
  expect(showButtons()).toHaveLength(1)
  await goTo(user, 'Leia-me.txt', 'Leia-me.txt')
  expect(showButtons()).toHaveLength(1)

  await user.click(main().getByRole('button', { name: pt.shell.expandSidebar }))
  expect(sidebar()).toBeInTheDocument()
  await user.click(toggleButton()!)
  expect(sidebar()).toBeNull()
})

test('Ctrl+B does nothing inside a text field', async () => {
  const user = await renderApp()
  const editable = document.createElement('div')
  editable.setAttribute('contenteditable', '')
  editable.tabIndex = 0
  const area = document.createElement('textarea')
  document.body.append(editable, area)

  for (const field of [screen.getByRole('searchbox', { name: pt.sidebar.search }), area, editable]) {
    field.focus()
    await user.keyboard('{Control>}b{/Control}')
    expect(sidebar()).toBeInTheDocument()
  }
  editable.remove()
  area.remove()
})

const showButton = () => main().getByRole('button', { name: pt.shell.expandSidebar })
// Over the content, the column leaves the flow of the shell.
const column = () => document.querySelector('aside')!.parentElement!

test('a narrow window starts collapsed and opens the sidebar over the content', async () => {
  fakeWindowWidth(830)
  const user = await renderApp()
  expect(sidebar()).toBeNull()

  await user.click(showButton())
  expect(sidebar()).toBeInTheDocument()
  expect(column()).toHaveClass('absolute', 'shadow-pop')
  expect(column()).toHaveFocus()

  await user.keyboard('{Escape}')
  expect(sidebar()).toBeNull()
  expect(showButton()).toHaveFocus()

  await user.click(showButton())
  await user.click(screen.getByTestId('sidebar-scrim'))
  expect(sidebar()).toBeNull()
  expect(showButton()).toHaveFocus()
})

test('choosing a document closes the sidebar of a narrow window', async () => {
  fakeWindowWidth(830)
  const user = await renderApp()

  for (const [row, heading] of [['Leia-me.txt', 'Leia-me.txt'], [pt.sidebar.inbox, pt.inbox.title], [pt.sidebar.trash, pt.trash.title]]) {
    await user.click(screen.getByRole('button', { name: pt.shell.expandSidebar }))
    await user.click(nav(row))
    await main().findByRole('heading', { name: heading })
    expect(sidebar()).toBeNull()
    // Esc closes it over any view, the document and its shortcuts included.
    await user.click(screen.getByRole('button', { name: pt.shell.expandSidebar }))
    await user.keyboard('{Escape}')
    expect(sidebar()).toBeNull()
  }

  await user.click(showButton())
  await user.click(nav(pt.sidebar.home))
  await main().findByRole('heading', { name: pt.home.title })
  expect(sidebar()).toBeNull()
})

test('crossing 860px both ways always leaves a way to open the sidebar', async () => {
  const resize = fakeWindowWidth(1200)
  const user = await renderApp()
  for (const collapsedByHand of [false, true]) {
    if (collapsedByHand) await collapse(user)
    resize(860)
    expect(sidebar()).toBeNull()
    // Widened while collapsed, it is back beside the content.
    resize(861)
    expect(sidebar()).toBeInTheDocument()
    resize(860)
    await user.click(showButton())
    expect(sidebar()).toBeInTheDocument()
    resize(861)
    expect(sidebar()).toBeInTheDocument()
    expect(column()).not.toHaveClass('absolute')
    expect(screen.queryByTestId('sidebar-scrim')).toBeNull()
    expect(showButtons()).toHaveLength(0)
  }
})

const openOverlay = (user: ReturnType<typeof userEvent.setup>) => user.click(showButton())
const readme = () => tree().findByRole('button', { name: 'Leia-me.txt' })

test('Esc during a drag stops the drag and leaves the sidebar open', async () => {
  fakeWindowWidth(830)
  const user = await renderApp()
  await openOverlay(user)
  const row = await readme()
  document.elementFromPoint = vi.fn(() => null)

  fireEvent.pointerDown(row, { button: 0, clientX: 20, clientY: 20 })
  fireEvent.pointerMove(window, { clientX: 40, clientY: 60 })
  await user.keyboard('{Escape}')
  expect(sidebar()).toBeInTheDocument()

  await user.keyboard('{Escape}')
  expect(sidebar()).toBeNull()
})

test('choosing a view in a narrow window leaves the focus on its show button', async () => {
  fakeWindowWidth(830)
  const user = await renderApp()

  for (const [row, heading] of [[pt.sidebar.inbox, pt.inbox.title], [pt.sidebar.trash, pt.trash.title], ['Leia-me.txt', 'Leia-me.txt'], [pt.sidebar.home, pt.home.title]]) {
    await openOverlay(user)
    await user.click(nav(row))
    await main().findByRole('heading', { name: heading })
    await waitFor(() => expect(showButton()).toHaveFocus())
  }
})

test('choosing a view in the drawer leaves the focus on its menu button', async () => {
  asAndroid()
  mockCommands(workspaceCommands())
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  const user = userEvent.setup()
  const menuButton = () => screen.getByRole('button', { name: pt.shell.openMenu })

  await user.click(menuButton())
  await user.click(await readme())
  await main().findByRole('heading', { name: 'Leia-me.txt' })

  await waitFor(() => expect(menuButton()).toHaveFocus())
})

test('widening the window keeps the focus inside the sidebar', async () => {
  const resize = fakeWindowWidth(830)
  const user = await renderApp()
  // Opened from a control of the view that stays on screen when widened.
  main().getByRole('button', { name: new RegExp(pt.home.actions.newProject.title) }).focus()
  await user.keyboard('{Control>}b{/Control}')
  const search = screen.getByRole('searchbox', { name: pt.sidebar.search })
  search.focus()

  resize(1200)

  expect(search).toHaveFocus()
})

test('a document opened from outside the rows closes the sidebar of a narrow window', async () => {
  fakeWindowWidth(830)
  const aula = { id: 'd-aula', path: [1], name: 'Aula.txt', format: 'txt' as const, valid: true, protected: false, size: 10, modifiedAt: 0, createdAt: null }
  const user = await renderApp({
    'plugin:dialog|open': () => ['/media/pen/Aula.txt'],
    get_destinations: () => [{ path: [70], name: 'Faculdade', kind: 'Folder', icon: null }],
    get_last_destination: () => null,
    import_documents: () => ({ imported: [aula], skipped: 0, unreadable: 0, alreadyInWorkspace: [] }),
  })
  await openOverlay(user)

  await user.click(within(sidebar()!).getByRole('button', { name: pt.sidebar.import }))
  await user.click(within(await screen.findByRole('dialog', { name: pt.import.title })).getByRole('button', { name: 'Faculdade' }))
  await main().findByRole('heading', { name: 'Aula.txt' })

  expect(sidebar()).toBeNull()
})

test('Ctrl+B does nothing while a dialog or a menu is open', async () => {
  const resize = fakeWindowWidth(1200)
  const user = await renderApp()
  within(sidebar()!).getByRole('button', { name: pt.preferences.theme.label }).focus()
  await user.keyboard('{Enter}')
  await screen.findByRole('menu')
  await user.keyboard('{Control>}b{/Control}')
  expect(column()).not.toHaveAttribute('inert')
  await user.keyboard('{Escape}')

  resize(830)
  await user.click(main().getByRole('button', { name: new RegExp(pt.home.actions.newProject.title) }))
  await screen.findByRole('dialog')
  await user.keyboard('{Tab}{Control>}b{/Control}')
  expect(column()).toHaveAttribute('inert')
})

test('the main area is out of reach under the sidebar of a narrow window', async () => {
  fakeWindowWidth(830)
  const user = await renderApp()
  const area = screen.getByRole('main')

  await openOverlay(user)
  expect(area).toHaveAttribute('inert')
  expect(screen.getByRole('status').closest('[inert]')).toBeNull()

  await user.keyboard('{Escape}')
  expect(area).not.toHaveAttribute('inert')
  expect(showButton()).toHaveFocus()
})

test('collapsing and showing the sidebar move the focus to the button that undoes it', async () => {
  const user = await renderApp()
  const collapseButton = () => screen.getByRole('button', { name: pt.shell.collapseSidebar })

  await collapse(user)
  expect(showButton()).toHaveFocus()
  expect(showButton()).toHaveAttribute('aria-expanded', 'false')
  await user.click(showButton())
  expect(collapseButton()).toHaveFocus()

  // By the keyboard, the focus only moves when the sidebar takes it away.
  await user.keyboard('{Control>}b{/Control}')
  expect(showButton()).toHaveFocus()
  // Showing takes that button away, so the focus cannot stay on it.
  await user.keyboard('{Control>}b{/Control}')
  expect(collapseButton()).toHaveFocus()
  await user.keyboard('{Control>}b{/Control}')
  const elsewhere = main().getByRole('button', { name: new RegExp(pt.home.actions.newProject.title) })
  elsewhere.focus()
  await user.keyboard('{Control>}b{/Control}')
  expect(elsewhere).toHaveFocus()
})

test('collapsing after widening goes to the show button, not to who opened the sidebar', async () => {
  const resize = fakeWindowWidth(830)
  const user = await renderApp()
  main().getByRole('button', { name: new RegExp(pt.home.actions.newProject.title) }).focus()
  await user.keyboard('{Control>}b{/Control}')
  resize(1200)

  await collapse(user)

  expect(showButton()).toHaveFocus()
})

test('releasing on the row after Esc stopped its drag does not open the document', async () => {
  const user = await renderApp()
  const row = await readme()
  document.elementFromPoint = vi.fn(() => null)

  fireEvent.pointerDown(row, { button: 0, clientX: 20, clientY: 20 })
  fireEvent.pointerMove(window, { clientX: 40, clientY: 60 })
  await user.keyboard('{Escape}')
  // The button stays down for a while before it is released.
  await act(() => new Promise((resolve) => setTimeout(resolve, 10)))
  fireEvent.pointerUp(row, { clientX: 20, clientY: 20 })
  fireEvent.click(row)

  expect(main().queryByRole('heading', { name: 'Leia-me.txt' })).toBeNull()
  // The next click is a click again.
  await user.click(row)
  expect(await main().findByRole('heading', { name: 'Leia-me.txt' })).toBeInTheDocument()
})

test('a held Esc stops the search and leaves the sidebar open', async () => {
  fakeWindowWidth(830)
  const user = await renderApp()
  await openOverlay(user)
  const search = screen.getByRole('searchbox', { name: pt.sidebar.search })
  await user.type(search, 'a')

  fireEvent.keyDown(search, { key: 'Escape' })
  fireEvent.keyDown(search, { key: 'Escape', repeat: true })

  expect(search).toHaveValue('')
  expect(sidebar()).toBeInTheDocument()
})

// jsdom never scrolls on focus: what keeps the page still is how it is asked for.
test('collapsing the sidebar keeps the library where it was', async () => {
  const resize = fakeWindowWidth(1200)
  const user = await renderApp()
  const focus = vi.spyOn(HTMLElement.prototype, 'focus')
  const askedOfShowButton = () => focus.mock.calls.filter((_, call) => focus.mock.contexts[call] === showButton()).at(-1)
  const expectFocusWithoutScroll = () => {
    expect(showButton()).toHaveFocus()
    expect(askedOfShowButton()).toEqual([{ preventScroll: true }])
  }

  await collapse(user)
  expectFocusWithoutScroll()
  await user.click(showButton())
  await user.keyboard('{Control>}b{/Control}')
  expectFocusWithoutScroll()

  // Choosing a view: its button mounts only after the sidebar asked for it.
  resize(830)
  await user.click(showButton())
  await user.click(nav(pt.sidebar.inbox))
  await main().findByRole('heading', { name: pt.inbox.title })
  expectFocusWithoutScroll()
  await user.click(showButton())
  await user.click(nav(pt.sidebar.home))
  await main().findByRole('heading', { name: pt.home.title })
  expectFocusWithoutScroll()
  // A view that changes under the focused button: the next view's one takes it.
  resize(1200)
  const row = await readme()
  await collapse(user)
  fireEvent.click(row)
  await main().findByRole('heading', { name: 'Leia-me.txt' })
  expectFocusWithoutScroll()
  focus.mockRestore()
})
