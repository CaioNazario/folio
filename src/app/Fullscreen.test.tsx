import { mockWindows } from '@tauri-apps/api/mocks'
import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// The sidebar and the drawer in fullscreen (Design/specs/14-fullscreen.md, "Layout" and "Botão da gaveta").

async function renderApp() {
  mockWindows('main')
  mockCommands({ ...workspaceCommands(), 'plugin:window|set_fullscreen': () => null, 'plugin:window|is_fullscreen': () => true })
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
