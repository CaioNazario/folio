import { mockWindows } from '@tauri-apps/api/mocks'
import { fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// The sidebar and the drawer in fullscreen (Design/specs/14-fullscreen.md, "Layout" and "Botão da gaveta").

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  mockWindows('main')
  mockCommands({ ...workspaceCommands(overrides), 'plugin:window|set_fullscreen': () => null, 'plugin:window|is_fullscreen': () => true })
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  return userEvent.setup()
}

const sidebar = () => screen.queryByRole('complementary', { name: pt.shell.sidebar })
const rail = () => screen.queryByRole('button', { name: pt.shell.expandSidebar })
const drawerButton = () => screen.queryByRole('button', { name: pt.shell.openMenu })
const drawerOpen = () => sidebar()?.closest('[inert]') === null

async function openDocument(user: ReturnType<typeof userEvent.setup>) {
  const projects = within(sidebar()!).getByRole('region', { name: pt.sidebar.projects })
  await user.click(within(projects).getByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByRole('heading', { name: 'Leia-me.txt' })
}

test('the sidebar leaves without the strip when fullscreen starts', async () => {
  const user = await renderApp()
  await openDocument(user)

  await user.keyboard('{F11}')

  expect(rail()).toBeNull()
  expect(drawerOpen()).toBe(false)
})

test('the sidebar comes back open when fullscreen ends', async () => {
  const user = await renderApp()
  await openDocument(user)

  await user.keyboard('{F11}')
  await user.keyboard('{F11}')

  expect(sidebar()).toBeInTheDocument()
  expect(drawerOpen()).toBe(true)
  expect(rail()).toBeNull()
})

test('the sidebar comes back collapsed when fullscreen ends', async () => {
  const user = await renderApp()
  await openDocument(user)
  await user.click(screen.getByRole('button', { name: pt.shell.collapseSidebar }))

  await user.keyboard('{F11}')
  await user.keyboard('{F11}')

  expect(sidebar()).toBeNull()
  expect(rail()).toBeInTheDocument()
})

test('the header over the document has the drawer button only in fullscreen', async () => {
  const user = await renderApp()
  await openDocument(user)
  expect(drawerButton()).toBeNull()

  await user.keyboard('{F11}')
  await user.click(screen.getByTestId('top-strip'))
  expect(drawerButton()).toBeInTheDocument()

  await user.keyboard('{F11}')
  expect(drawerButton()).toBeNull()
})

test('the drawer button of the header opens the sidebar as a drawer over the document on desktop', async () => {
  const user = await renderApp()
  await openDocument(user)
  await user.keyboard('{F11}')
  expect(drawerOpen()).toBe(false)

  await user.click(screen.getByTestId('top-strip'))
  await user.click(drawerButton()!)

  expect(drawerOpen()).toBe(true)
  expect(screen.getByRole('heading', { name: 'Leia-me.txt' })).toBeInTheDocument()
})

test('Ctrl+B opens and closes the drawer in fullscreen', async () => {
  const user = await renderApp()
  await openDocument(user)
  await user.keyboard('{F11}')

  await user.keyboard('{Control>}b{/Control}')
  expect(drawerOpen()).toBe(true)

  await user.keyboard('{Control>}b{/Control}')
  expect(drawerOpen()).toBe(false)
})

test('opening a document from the drawer closes it and keeps fullscreen', async () => {
  const user = await renderApp()
  await openDocument(user)
  await user.keyboard('{F11}')
  await user.click(screen.getByTestId('top-strip'))
  await user.click(drawerButton()!)

  const projects = within(sidebar()!).getByRole('region', { name: pt.sidebar.projects })
  await user.click(within(projects).getByRole('button', { name: 'Leia-me.txt' }))

  expect(drawerOpen()).toBe(false)
  expect(drawerButton()).toBeInTheDocument()
})

test('Esc closes the drawer before it leaves fullscreen', async () => {
  const user = await renderApp()
  await openDocument(user)
  await user.keyboard('{F11}')
  await user.click(screen.getByTestId('top-strip'))
  await user.click(drawerButton()!)

  await user.keyboard('{Escape}')
  expect(drawerOpen()).toBe(false)
  expect(drawerButton()).toBeInTheDocument()

  await user.keyboard('{Escape}')
  expect(drawerButton()).toBeNull()
})

test('the drawer starts closed on the next fullscreen', async () => {
  const user = await renderApp()
  await openDocument(user)
  await user.keyboard('{F11}')
  await user.click(screen.getByTestId('top-strip'))
  await user.click(drawerButton()!)
  await user.keyboard('{F11}')

  await user.keyboard('{F11}')

  expect(drawerOpen()).toBe(false)
})

test('Esc closes a dialog over the document and stays in fullscreen', async () => {
  const metadata = { title: null, author: null, subject: null, keywords: [], createdAt: null, modifiedAt: null, pages: null, extra: {} }
  const document = { ...ROOT.documents[0], id: 'd-readme' }
  const user = await renderApp({ get_properties: () => ({ document, location: [], metadata, convertedFrom: null, derivatives: [] }) })
  await openDocument(user)
  await user.keyboard('{F11}')
  await user.click(screen.getByTestId('top-strip'))
  await user.click(screen.getByRole('button', { name: pt.document.more }))
  await user.click(screen.getByRole('menuitem', { name: pt.document.properties }))
  await screen.findByRole('dialog')

  await user.keyboard('{Escape}')

  expect(screen.queryByRole('dialog')).toBeNull()
  expect(screen.queryByRole('button', { name: pt.document.stage.enterFullscreen })).toBeNull()
})

const NOTES = { fileName: [78], name: 'Notas.txt', format: 'txt', valid: true, protected: false, size: 10, modifiedAt: 0 }

async function previewInFullscreen() {
  const user = await renderApp({
    list_inbox: () => [NOTES],
    get_inbox_text_content: () => ({ text: 'Notas da aula', truncated: false }),
    get_destinations: () => [],
    get_last_destination: () => null,
  })
  await user.click(within(sidebar()!).getByRole('button', { name: pt.sidebar.inbox }))
  await user.click(await within(screen.getByRole('main')).findByRole('button', { name: /Notas\.txt/ }))
  await screen.findByText('Notas da aula')
  await user.keyboard('{F11}')
  await user.click(screen.getByTestId('top-strip'))
  await user.click(screen.getByRole('button', { name: pt.inbox.move }))
  await screen.findByRole('menu')
  return user
}

test('Esc closes a menu of an inbox preview and stays in fullscreen', async () => {
  const user = await previewInFullscreen()

  await user.keyboard('{Escape}')

  expect(screen.queryByRole('menu')).toBeNull()
  expect(screen.getByRole('button', { name: pt.document.stage.exitFullscreen })).toBeInTheDocument()
})

test('a click on a preview does not hide the header while one of its menus is open', async () => {
  await previewInFullscreen()

  fireEvent.click(screen.getByText('Notas da aula'))

  expect(screen.getByTestId('header-bar')).not.toHaveAttribute('inert')
})

const stage = () => screen.getByRole('region', { name: pt.document.stage.label })

test('leaving with Esc keeps the focus on the document', async () => {
  const user = await renderApp()
  await openDocument(user)
  await user.keyboard('{F11}')
  await vi.waitFor(() => expect(stage()).toHaveFocus())

  await user.keyboard('{Escape}')
  await new Promise((resolve) => setTimeout(resolve, 100))

  expect(stage()).toHaveFocus()
})

test('entering with F11 while a menu is open leaves the focus on the document', async () => {
  const user = await renderApp()
  await openDocument(user)
  await user.click(screen.getByRole('button', { name: pt.document.more }))
  await screen.findByRole('menu')

  await user.keyboard('{F11}')

  await vi.waitFor(() => expect(stage()).toHaveFocus())
})
