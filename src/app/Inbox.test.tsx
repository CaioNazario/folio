import { emit } from '@tauri-apps/api/event'
import { act, fireEvent, render, screen, within } from '@testing-library/react'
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
  const { calls, user } = await openInbox({ pick_inbox_dir: () => '/home/ana/Baixados' })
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

const NOTAS: InboxDocument = { ...EDITAL, fileName: [78, 116], name: 'Notas.txt', format: 'txt' }
const FACULDADE = [70]
const TCC = [70, 47, 84]
const DESTINATIONS = {
  get_destinations: () => [
    { path: FACULDADE, name: 'Faculdade', kind: 'Folder', icon: null },
    { path: TCC, name: 'TCC', kind: 'Folder', icon: null },
  ],
  get_last_destination: () => null,
}
const MOVED = { id: 'd-notas', path: [1], name: 'Notas.txt', format: 'txt', valid: true, protected: false, size: 10, modifiedAt: 0, createdAt: null }

async function moveTo(user: ReturnType<typeof userEvent.setup>, scope: ReturnType<typeof within>, label: string) {
  await user.click(scope.getAllByRole('button', { name: pt.inbox.move })[0])
  await user.click(await screen.findByRole('menuitem', { name: label }))
}

test('opening a file of the inbox previews it without recording anything', async () => {
  const { calls, user } = await openInbox({
    list_inbox: () => [NOTAS],
    get_inbox_text_content: () => ({ text: 'Notas da aula', truncated: false }),
  })
  await user.click(main().getByRole('button', { name: /Notas\.txt/ }))

  expect(await main().findByText('Notas da aula')).toBeInTheDocument()
  const header = within(main().getByTestId('header-bar'))
  expect(header.getByRole('heading', { name: 'Notas.txt' })).toBeInTheDocument()
  expect(header.queryByText(pt.inbox.title)).not.toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'get_inbox_text_content', args: { fileName: NOTAS.fileName } })
  expect(calls.map(({ cmd }) => cmd)).not.toContain('record_opened')
})

test('moving a file puts it in the chosen folder and confirms it', async () => {
  const { calls, user } = await openInbox({ list_inbox: () => [NOTAS], ...DESTINATIONS, move_from_inbox: () => MOVED })
  await moveTo(user, main(), 'Faculdade/TCC')

  expect(calls).toContainEqual({ cmd: 'move_from_inbox', args: { fileName: NOTAS.fileName, dest: TCC } })
  expect(await screen.findByText('Movido para Faculdade/TCC')).toBeInTheDocument()
})

test('the last destination comes first in the move menu', async () => {
  const { user } = await openInbox({ list_inbox: () => [NOTAS], ...DESTINATIONS, get_last_destination: () => TCC })
  await user.click(main().getByRole('button', { name: pt.inbox.move }))

  const items = await screen.findAllByRole('menuitem')
  expect(screen.getByText(pt.inbox.lastDestination)).toBeInTheDocument()
  expect(items.map((item) => item.textContent)).toEqual(['Faculdade/TCC', 'Faculdade', 'Faculdade/TCC'])
})

test('moving the previewed file opens it from the workspace', async () => {
  const { calls, user } = await openInbox({
    list_inbox: () => [NOTAS],
    get_inbox_text_content: () => ({ text: 'Notas da aula', truncated: false }),
    ...DESTINATIONS,
    move_from_inbox: () => MOVED,
  })
  await user.click(main().getByRole('button', { name: /Notas\.txt/ }))
  await moveTo(user, main(), 'Faculdade')

  await screen.findByText('Movido para Faculdade')
  expect(calls).toContainEqual({ cmd: 'open_document', args: { id: 'd-notas' } })
})

test('trashing a file of the inbox confirms it', async () => {
  const { calls, user } = await openInbox({ list_inbox: () => [NOTAS] })
  await user.click(main().getByRole('button', { name: pt.document.more }))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.trash }))

  expect(calls).toContainEqual({ cmd: 'trash_from_inbox', args: { fileName: NOTAS.fileName } })
  expect(await screen.findByText('Notas.txt foi para a lixeira')).toBeInTheDocument()
})

test('Mostrar na pasta shows a file of the inbox in the file manager', async () => {
  const { calls, user } = await openInbox({ list_inbox: () => [NOTAS], show_inbox_file_in_folder: () => null })
  await user.click(main().getByRole('button', { name: pt.document.more }))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.showInFolder }))

  expect(calls).toContainEqual({ cmd: 'show_inbox_file_in_folder', args: { fileName: NOTAS.fileName } })
})

test('a file of the inbox opens its menu with a right click', async () => {
  const { calls, user } = await openInbox({ list_inbox: () => [NOTAS], show_inbox_file_in_folder: () => null })
  fireEvent.contextMenu(main().getByRole('button', { name: /Notas\.txt/ }))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.showInFolder }))

  expect(calls).toContainEqual({ cmd: 'show_inbox_file_in_folder', args: { fileName: NOTAS.fileName } })
})

test('a file gone from the inbox before the move is reported', async () => {
  const gone = () => {
    throw { kind: 'InboxDocumentNotFound', name: 'Notas.txt' }
  }
  const { user } = await openInbox({ list_inbox: () => [NOTAS], ...DESTINATIONS, move_from_inbox: gone })
  await moveTo(user, main(), 'Faculdade')

  expect(await screen.findByText('Notas.txt não está mais na pasta da Entrada')).toBeInTheDocument()
})
