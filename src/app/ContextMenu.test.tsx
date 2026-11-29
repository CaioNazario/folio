import { fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// Right click on a document row (specs/10-compartilhamento.md, "Onde as
// ações aparecem").

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands(overrides))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await sidebar.findByRole('button', { name: 'Leia-me.txt' })
  return { calls, sidebar, user: userEvent.setup() }
}

const section = (sidebar: ReturnType<typeof within>, name: string) => within(sidebar.getByRole('region', { name }))

test('a document of the tree opens its menu with the items of the More menu', async () => {
  const { sidebar } = await renderApp()

  fireEvent.contextMenu(section(sidebar, pt.sidebar.projects).getByRole('button', { name: 'Leia-me.txt' }))

  const items = (await screen.findAllByRole('menuitem')).map((item) => item.textContent)
  expect(items).toEqual([pt.document.rename, pt.document.showInFolder, pt.document.properties, pt.document.trash])
})

test('trashing from the menu of a tree row sends that document to the trash', async () => {
  const { calls, sidebar, user } = await renderApp({ trash_document: () => null })

  fireEvent.contextMenu(section(sidebar, pt.sidebar.projects).getByRole('button', { name: 'Leia-me.txt' }))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.trash }))

  expect(calls).toContainEqual({ cmd: 'trash_document', args: { id: 'd-readme' } })
  expect(await screen.findByText('Leia-me.txt foi para a lixeira')).toBeInTheDocument()
})

test('renaming from the menu of a recent asks its name, not the open document', async () => {
  const { sidebar, user } = await renderApp()

  fireEvent.contextMenu(section(sidebar, pt.sidebar.recents).getByRole('button', { name: 'Trabalho v3.txt' }))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.rename }))

  const dialog = within(screen.getByRole('dialog', { name: pt.document.renameDialog.title }))
  expect(dialog.getByRole('textbox', { name: pt.document.renameDialog.name })).toHaveValue('Trabalho v3')
})

test('Mostrar na pasta from the menu of a recent shows that document', async () => {
  const { calls, sidebar, user } = await renderApp({ show_document_in_folder: () => null })

  fireEvent.contextMenu(section(sidebar, pt.sidebar.recents).getByRole('button', { name: 'Trabalho v3.txt' }))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.showInFolder }))

  expect(calls).toContainEqual({ cmd: 'show_document_in_folder', args: { id: 'd-v3' } })
})

test('Propriedades from the menu of a tree row opens that document properties', async () => {
  const { calls, sidebar, user } = await renderApp({ get_properties: () => null })

  fireEvent.contextMenu(section(sidebar, pt.sidebar.projects).getByRole('button', { name: 'Leia-me.txt' }))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.properties }))

  expect(calls).toContainEqual({ cmd: 'get_properties', args: { id: 'd-readme' } })
})
