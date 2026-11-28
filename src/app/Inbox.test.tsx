import { emit } from '@tauri-apps/api/event'
import { act, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { InboxDocument } from '@/lib/bindings/InboxDocument'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// The inbox (specs/09-entrada.md): its row in the sidebar and its view.

const EDITAL: InboxDocument = {
  fileName: [69, 100],
  name: 'Edital.pdf',
  format: 'pdf',
  valid: true,
  protected: false,
  size: 2 * 1024 * 1024,
  modifiedAt: Date.now() - 60_000,
}

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands(overrides))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  return { calls, user: userEvent.setup() }
}

const sidebar = () => within(screen.getByRole('complementary', { name: pt.shell.sidebar }))
const main = () => within(screen.getByRole('main'))
const inboxRow = () => sidebar().getByRole('button', { name: pt.sidebar.inbox })

async function openInbox(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const app = await renderApp(overrides)
  await app.user.click(inboxRow())
  await main().findByRole('heading', { name: pt.inbox.title })
  return app
}

test('the inbox row opens the documents of the downloads folder', async () => {
  await openInbox({ list_inbox: () => [EDITAL] })

  expect(inboxRow()).toHaveAttribute('aria-current', 'page')
  expect(main().getByText('~/Downloads')).toBeInTheDocument()
  expect(within(main().getByRole('list', { name: pt.inbox.title })).getByText('Edital.pdf')).toBeInTheDocument()
})

test('an empty inbox says there is nothing new', async () => {
  await openInbox()

  expect(main().getByText(pt.inbox.empty)).toBeInTheDocument()
})

test('a download that finishes shows up without any action', async () => {
  await openInbox()
  await act(() => emit('inbox', [EDITAL]))

  expect(await main().findByText('Edital.pdf')).toBeInTheDocument()
})

test('a missing inbox folder offers to choose another', async () => {
  const missing = () => {
    throw { kind: 'InboxNotFound', path: '/home/ana/Downloads' }
  }
  await openInbox({ list_inbox: missing })

  expect(await main().findByText('Pasta não encontrada: /home/ana/Downloads')).toBeInTheDocument()
  expect(main().getByRole('button', { name: pt.inbox.chooseDir })).toBeInTheDocument()
})

test('changing the folder stores it and lists the inbox again', async () => {
  const { calls, user } = await openInbox({ 'plugin:dialog|open': () => '/home/ana/Baixados' })
  await user.click(main().getByRole('button', { name: pt.inbox.changeDir }))

  expect(calls).toContainEqual({ cmd: 'set_inbox_dir', args: { dir: '/home/ana/Baixados' } })
  expect(calls.filter(({ cmd }) => cmd === 'list_inbox')).toHaveLength(2)
})

test('an inbox inside the workspace leaves the sidebar and is not listed', async () => {
  const { calls } = await renderApp({ is_inbox_hidden: () => true })

  expect(sidebar().queryByRole('button', { name: pt.sidebar.inbox })).not.toBeInTheDocument()
  expect(calls.map(({ cmd }) => cmd)).not.toContain('list_inbox')
})

test('the logo leaves the inbox for the Home', async () => {
  const { user } = await openInbox()
  await user.click(sidebar().getByRole('button', { name: pt.sidebar.home }))

  expect(main().getByRole('heading', { name: pt.home.title })).toBeInTheDocument()
  expect(inboxRow()).not.toHaveAttribute('aria-current')
})
