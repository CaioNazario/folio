import { fireEvent, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { FACULDADE_CONTENTS, ROOT, workspaceCommands } from './fixtures'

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
  expect(items).toEqual([pt.document.rename, pt.document.showInFolder, pt.document.copyFile, pt.document.properties, pt.document.trash])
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

const faculdadeRow = (sidebar: ReturnType<typeof within>) => section(sidebar, pt.sidebar.projects).getByRole('button', { name: 'Faculdade' })

test('a folder of the tree opens its menu with rename, show, icon and trash', async () => {
  const { sidebar } = await renderApp()

  fireEvent.contextMenu(faculdadeRow(sidebar))

  const items = (await screen.findAllByRole('menuitem')).map((item) => item.textContent)
  expect(items).toEqual([pt.document.rename, pt.document.showInFolder, pt.folders.icon, pt.document.trash])
})

test('choosing an icon in the folder menu gives it to the folder', async () => {
  const { calls, sidebar, user } = await renderApp({ set_dir_icon: () => null })
  fireEvent.contextMenu(faculdadeRow(sidebar))
  await user.click(await screen.findByRole('menuitem', { name: pt.folders.icon }))
  // A click without the pointer's path: in jsdom, leaving the trigger closes the submenu.
  fireEvent.click(await screen.findByRole('menuitem', { name: pt.folders.icons['book-open'] }))

  expect(calls).toContainEqual({ cmd: 'set_dir_icon', args: { path: [70], icon: 'book-open' } })
})

test('a folder with an icon shows it in the tree', async () => {
  const withIcon = { ...ROOT, folders: [{ ...ROOT.folders[0], icon: 'graduation-cap' }] }
  const listDir = (args: unknown) => ((args as { parent: number[] | null }).parent ? FACULDADE_CONTENTS : withIcon)
  const { sidebar } = await renderApp({ list_dir: listDir })

  expect(faculdadeRow(sidebar).parentElement?.querySelector('.lucide-graduation-cap')).not.toBeNull()
})

test('renaming a folder sends its whole new name', async () => {
  const { calls, sidebar, user } = await renderApp({ rename_dir: () => [77] })
  fireEvent.contextMenu(faculdadeRow(sidebar))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.rename }))

  const dialog = within(screen.getByRole('dialog', { name: pt.folders.renameDialog.title }))
  const field = dialog.getByRole('textbox', { name: pt.folders.renameDialog.name })
  expect(field).toHaveValue('Faculdade')
  await user.clear(field)
  await user.type(field, 'Mestrado')
  await user.click(dialog.getByRole('button', { name: pt.folders.renameDialog.submit }))

  expect(calls).toContainEqual({ cmd: 'rename_dir', args: { path: [70], newName: 'Mestrado' } })
  expect(await screen.findByText('Renomeado para Mestrado')).toBeInTheDocument()
})

test('trashing a folder asks first, then sends it to the trash', async () => {
  const { calls, sidebar, user } = await renderApp({ trash_dir: () => null })
  fireEvent.contextMenu(faculdadeRow(sidebar))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.trash }))

  expect(calls.some(({ cmd }) => cmd === 'trash_dir')).toBe(false)
  const dialog = within(screen.getByRole('dialog', { name: pt.folders.trashDialog.title }))
  await user.click(dialog.getByRole('button', { name: pt.folders.trashDialog.confirm }))

  expect(calls).toContainEqual({ cmd: 'trash_dir', args: { path: [70] } })
  expect(await screen.findByText('Faculdade foi para a lixeira')).toBeInTheDocument()
})

test('Mostrar na pasta on a folder opens that folder', async () => {
  const { calls, sidebar, user } = await renderApp({ show_dir_in_folder: () => null })
  fireEvent.contextMenu(faculdadeRow(sidebar))
  await user.click(await screen.findByRole('menuitem', { name: pt.document.showInFolder }))

  expect(calls).toContainEqual({ cmd: 'show_dir_in_folder', args: { path: [70] } })
})
