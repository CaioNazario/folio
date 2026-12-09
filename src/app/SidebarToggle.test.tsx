import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// Collapsing the sidebar (Design/specs/02-layout.md, "Recolher a sidebar").

async function renderApp() {
  mockCommands(workspaceCommands())
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  return userEvent.setup()
}

const sidebar = () => screen.queryByRole('complementary', { name: pt.shell.sidebar })

test('the sidebar collapses to a strip and comes back as it was', async () => {
  const user = await renderApp()

  await user.click(screen.getByRole('button', { name: pt.shell.collapseSidebar }))
  expect(sidebar()).toBeNull()

  await user.click(screen.getByRole('button', { name: pt.shell.expandSidebar }))
  expect(sidebar()).toBeInTheDocument()
  expect(screen.queryByRole('button', { name: pt.shell.expandSidebar })).toBeNull()
})

test('Ctrl+B toggles the sidebar', async () => {
  const user = await renderApp()

  await user.keyboard('{Control>}b{/Control}')
  expect(sidebar()).toBeNull()

  await user.keyboard('{Control>}b{/Control}')
  expect(sidebar()).toBeInTheDocument()
})

test('Ctrl+B in a text field leaves the sidebar alone', async () => {
  const user = await renderApp()

  await user.click(screen.getByRole('searchbox', { name: pt.sidebar.search }))
  await user.keyboard('{Control>}b{/Control}')

  expect(sidebar()).toBeInTheDocument()
})
