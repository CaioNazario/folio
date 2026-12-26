import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// The Folio trash in the window (Design/specs/13-lixeira.md).

const DAY = 24 * 60 * 60 * 1000
const item = (extra: object) => ({ kind: 'document', format: null, origin: 'workspace', deletedAt: Date.now() - DAY, purgeAt: Date.now() + 29 * DAY, ...extra })
const TRABALHO = item({ id: 'u-1', name: 'Trabalho.pdf', originalPath: 'Faculdade/Trabalho.pdf' })
const ANTIGOS = item({ id: 'u-2', name: 'Antigos', kind: 'dir', originalPath: 'Antigos' })
const EDITAL = item({ id: 'u-3', name: 'Edital.pdf', origin: 'inbox', originalPath: null })

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands(overrides))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  return { calls, sidebar, user: userEvent.setup() }
}

const openTrash = async (sidebar: ReturnType<typeof within>, user: ReturnType<typeof userEvent.setup>) =>
  user.click(await sidebar.findByRole('button', { name: pt.sidebar.trash }))

test('the sidebar row counts the items of the trash', async () => {
  const { sidebar } = await renderApp({ list_trash: () => [TRABALHO, ANTIGOS] })

  const row = await sidebar.findByRole('button', { name: pt.sidebar.trash })

  await waitFor(() => expect(row.parentElement).toHaveTextContent('2'))
})

test('an empty trash shows its text, with no button to empty it', async () => {
  const { sidebar, user } = await renderApp()
  await openTrash(sidebar, user)

  expect(await screen.findByText(pt.trash.isEmpty)).toBeInTheDocument()
  expect(screen.queryByRole('button', { name: pt.trash.emptyAction })).not.toBeInTheDocument()
})

test('the trash lists each item with where it was and the days it has left', async () => {
  const { sidebar, user } = await renderApp({ list_trash: () => [TRABALHO, ANTIGOS, EDITAL] })
  await openTrash(sidebar, user)

  const list = within(await screen.findByRole('list', { name: pt.trash.title }))
  expect(list.getByText('Trabalho.pdf')).toBeInTheDocument()
  expect(list.getByText('de Faculdade')).toBeInTheDocument()
  expect(list.getByText('da raiz do workspace')).toBeInTheDocument()
  expect(list.getByText('da Entrada')).toBeInTheDocument()
  expect(list.getAllByText('apagado de vez em 29 dias')).toHaveLength(3)
})

test('Restaurar restores the item and lists the trash again', async () => {
  let items = [TRABALHO]
  const restore = () => {
    items = []
    return null
  }
  const { calls, sidebar, user } = await renderApp({ list_trash: () => items, restore_from_trash: restore })
  await openTrash(sidebar, user)

  await user.click(await screen.findByRole('button', { name: 'Restaurar Trabalho.pdf' }))

  expect(calls).toContainEqual({ cmd: 'restore_from_trash', args: { id: 'u-1' } })
  expect(await screen.findByText('Trabalho.pdf foi restaurado')).toBeInTheDocument()
  expect(await screen.findByText(pt.trash.isEmpty)).toBeInTheDocument()
})

test('Esvaziar lixeira asks first and only then deletes everything', async () => {
  let items = [TRABALHO, ANTIGOS]
  const empty = () => {
    items = []
    return 2
  }
  const { calls, sidebar, user } = await renderApp({ list_trash: () => items, empty_trash: empty })
  await openTrash(sidebar, user)

  await user.click(await screen.findByRole('button', { name: pt.trash.emptyAction }))
  expect(calls.some(({ cmd }) => cmd === 'empty_trash')).toBe(false)
  const dialog = within(screen.getByRole('dialog', { name: pt.trash.emptyDialog.title }))
  await user.click(dialog.getByRole('button', { name: pt.trash.emptyDialog.confirm }))

  expect(await screen.findByText(pt.trash.emptied)).toBeInTheDocument()
  expect(await screen.findByText(pt.trash.isEmpty)).toBeInTheDocument()
})

test('the trash shows the format of every document', async () => {
  const items = ['csv', 'epub', 'png'].map((format) => item({ id: format, name: `Arquivo.${format}`, format, originalPath: `Arquivo.${format}` }))
  const { sidebar, user } = await renderApp({ list_trash: () => items })
  await openTrash(sidebar, user)

  const list = within(await screen.findByRole('list', { name: pt.trash.title }))
  expect(list.getByText('csv')).toBeInTheDocument()
  expect(list.getByText('epub')).toBeInTheDocument()
  expect(list.getByText('png')).toBeInTheDocument()
})
