import { act, fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// The drawer layout of Android (Design/specs/12-android.md).

type OsInternals = { __TAURI_OS_PLUGIN_INTERNALS__?: { platform: string } }

function setWidth(width: number) {
  Object.defineProperty(window, 'innerWidth', { configurable: true, value: width })
}

function setHeight(height: number) {
  Object.defineProperty(window, 'innerHeight', { configurable: true, value: height })
}

beforeEach(() => {
  ;(window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__ = { platform: 'android' }
  setWidth(393)
})

afterEach(() => {
  delete (window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__
  setWidth(1024)
  setHeight(768)
})

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands(overrides))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  return Object.assign(userEvent.setup(), { calls })
}

const sidebar = () => screen.getByRole('complementary', { name: pt.shell.sidebar })
const drawerOpen = () => sidebar().closest('[inert]') === null
const projects = () => within(sidebar()).getByRole('region', { name: pt.sidebar.projects })
const menuButton = () => screen.getByRole('button', { name: pt.shell.openMenu })

test('a narrow Android window puts the sidebar in a closed drawer, under a top bar', async () => {
  await renderApp()

  expect(drawerOpen()).toBe(false)
  expect(menuButton()).toHaveAttribute('aria-expanded', 'false')
  expect(screen.getAllByText(pt.home.title).length).toBeGreaterThan(1)
})

test('the menu button opens the drawer and the dimmed background closes it', async () => {
  const user = await renderApp()

  await user.click(menuButton())
  expect(drawerOpen()).toBe(true)

  await user.click(screen.getByTestId('drawer-scrim'))
  expect(drawerOpen()).toBe(false)
})

test('opening a document from the drawer closes it, and the document header opens it again', async () => {
  const user = await renderApp()

  await user.click(menuButton())
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))

  expect(drawerOpen()).toBe(false)
  expect(await screen.findByRole('heading', { name: 'Leia-me.txt' })).toBeInTheDocument()
  await user.click(menuButton())
  expect(drawerOpen()).toBe(true)
})

test('opening a folder keeps the drawer open', async () => {
  const user = await renderApp()

  await user.click(menuButton())
  await user.click(within(projects()).getByRole('button', { name: 'Faculdade' }))

  expect(await within(projects()).findByRole('button', { name: 'Trabalho v3.txt' })).toBeInTheDocument()
  expect(drawerOpen()).toBe(true)
})

test('a wide Android window keeps the desktop layout', async () => {
  setWidth(1200)
  await renderApp()

  expect(screen.queryByRole('button', { name: pt.shell.openMenu })).toBeNull()
  expect(sidebar().closest('[inert]')).toBeNull()
  expect(screen.getByRole('button', { name: pt.shell.collapseSidebar })).toBeInTheDocument()
})

test('a phone in landscape keeps the drawer, since the window is short', async () => {
  setWidth(895)
  setHeight(393)
  await renderApp()

  expect(menuButton()).toHaveAttribute('aria-expanded', 'false')
  expect(drawerOpen()).toBe(false)
})

test('a wide Android window still marks the platform, for the system bar margins', async () => {
  setWidth(1200)
  await renderApp()

  expect(document.documentElement.dataset.layout).toBeUndefined()
  expect(document.documentElement.dataset.platform).toBe('android')
})

test('the desktop has no drawer at any width', async () => {
  delete (window as OsInternals).__TAURI_OS_PLUGIN_INTERNALS__
  await renderApp()

  expect(screen.queryByRole('button', { name: pt.shell.openMenu })).toBeNull()
  expect(document.documentElement.dataset.platform).toBeUndefined()
})

test('the menu of a row pins it, since touch has no hover to show the pin', async () => {
  const user = await renderApp()

  await user.click(menuButton())
  fireEvent.contextMenu(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))
  const items = await screen.findAllByRole('menuitem')
  expect(items[0]).toHaveTextContent(pt.sidebar.pin.add)

  await user.click(items[0])
  expect(user.calls).toContainEqual({ cmd: 'toggle_favorite_document', args: { id: 'd-readme' } })
})

test('the menu of a favorite unpins it', async () => {
  const user = await renderApp()

  await user.click(menuButton())
  const favorites = within(sidebar()).getByRole('region', { name: pt.sidebar.favorites.title })
  fireEvent.contextMenu(within(favorites).getByRole('button', { name: 'Faculdade' }))

  expect((await screen.findAllByRole('menuitem'))[0]).toHaveTextContent(pt.sidebar.pin.remove)
})

test('in the document view, Mais holds "Converter para…", which opens the conversions', async () => {
  const user = await renderApp()
  await user.click(menuButton())
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByRole('heading', { name: 'Leia-me.txt' })

  await user.click(screen.getByRole('button', { name: pt.document.more }))
  const items = await screen.findAllByRole('menuitem')
  expect(items[0]).toHaveTextContent(pt.document.convertMenu)

  await user.click(items[0])
  expect(await screen.findByRole('menuitem', { name: new RegExp(pt.document.formats.pdf) })).toBeInTheDocument()
})

test('Android menus leave out the file clipboard and the file manager, and keep the trash', async () => {
  const user = await renderApp()
  await user.click(menuButton())
  fireEvent.contextMenu(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))

  const items = (await screen.findAllByRole('menuitem')).map((item) => item.textContent)
  expect(items).toEqual([pt.sidebar.pin.add, pt.document.rename, pt.document.properties, pt.document.trash])
})

test('the menu of an Android folder keeps renaming, the icon and the trash', async () => {
  const user = await renderApp()
  await user.click(menuButton())
  fireEvent.contextMenu(within(projects()).getByRole('button', { name: 'Faculdade' }))

  const items = (await screen.findAllByRole('menuitem')).map((item) => item.textContent)
  expect(items).toEqual([pt.sidebar.pin.remove, pt.document.rename, pt.folders.icon, pt.document.trash])
})

test('the preview of an inbox file has one top bar, its own', async () => {
  const notas = { fileName: [78, 116], name: 'Notas.txt', format: 'txt', valid: true, protected: false, size: 1024, modifiedAt: Date.now() }
  const user = await renderApp({ list_inbox: () => [notas], get_inbox_text_content: () => ({ text: 'Notas da aula', truncated: false }) })
  await user.click(menuButton())
  await user.click(within(sidebar()).getByRole('button', { name: pt.sidebar.inbox }))
  await user.click(await screen.findByRole('button', { name: /Notas\.txt/ }))

  await screen.findByText('Notas da aula')
  expect(screen.getAllByRole('button', { name: pt.shell.openMenu })).toHaveLength(1)
})

// jsdom measures no height: the touch size is the class that follows the root's platform mark.
test('the buttons of the first run have a touch height on Android', async () => {
  mockCommands({ get_storage_access: () => 'Denied', open_last_workspace: () => false, get_default_workspace_dir: () => '/app/Folio' })
  render(<App preferences={DEFAULT_PREFERENCES} />)

  const notNow = await screen.findByRole('button', { name: pt.workspace.access.notNow })
  expect(document.documentElement.dataset.platform).toBe('android')
  expect(notNow).toHaveClass('android:min-h-11')

  await userEvent.click(notNow)

  expect(await screen.findByRole('button', { name: pt.workspace.setup.create })).toHaveClass('android:min-h-11')
})

test('the back button leaves the trash for the home', async () => {
  const presses: { onmessage: (event: unknown) => void }[] = []
  const user = await renderApp({ 'plugin:app|register_listener': (args) => void presses.push((args as { handler: (typeof presses)[number] }).handler) })
  await user.click(menuButton())
  await user.click(within(sidebar()).getByRole('button', { name: new RegExp(`^${pt.sidebar.trash}`) }))
  await screen.findByRole('heading', { name: pt.trash.title })

  await vi.waitFor(() => expect(presses.length).toBeGreaterThan(0))
  act(() => presses.at(-1)!.onmessage({}))

  expect(await screen.findByRole('heading', { name: pt.home.title })).toBeInTheDocument()
})

test('the back button closes only a dialog open over the document in fullscreen', async () => {
  const presses: { onmessage: (event: unknown) => void }[] = []
  const metadata = { title: null, author: null, subject: null, keywords: [], createdAt: null, modifiedAt: null, pages: null, extra: {} }
  const user = await renderApp({
    'plugin:app|register_listener': (args) => void presses.push((args as { handler: (typeof presses)[number] }).handler),
    get_properties: () => ({ document: { ...ROOT.documents[0], id: 'd-readme' }, location: [], metadata, convertedFrom: null, derivatives: [] }),
  })
  await user.click(menuButton())
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByText('Conteúdo do trabalho')
  await user.click(screen.getByRole('button', { name: pt.document.stage.enterFullscreen }))
  await user.click(screen.getByTestId('top-strip'))
  await user.click(screen.getByRole('button', { name: pt.document.more }))
  await user.click(screen.getByRole('menuitem', { name: pt.document.properties }))
  await screen.findByRole('dialog', { name: pt.document.properties })
  await vi.waitFor(() => expect(presses.length).toBeGreaterThan(0))

  act(() => presses.at(-1)!.onmessage({}))

  await vi.waitFor(() => expect(screen.queryByRole('dialog', { name: pt.document.properties })).toBeNull())
  expect(screen.queryByRole('button', { name: pt.document.stage.enterFullscreen })).toBeNull()
})
