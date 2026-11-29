import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// Renaming and trashing the open document from its More menu
// (Design/specs/05-document-view.md, 5.3).

async function openMenuItem(item: string, overrides: Parameters<typeof workspaceCommands>[0]) {
  const calls = mockCommands(workspaceCommands(overrides))
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByText('Conteúdo do trabalho')
  await user.click(screen.getByRole('button', { name: pt.document.more }))
  await user.click(screen.getByRole('menuitem', { name: item }))
  return { calls, user }
}

const renameDialog = () => within(screen.getByRole('dialog', { name: pt.document.renameDialog.title }))
const nameField = () => renameDialog().getByRole('textbox', { name: pt.document.renameDialog.name })

test('Renomear asks the name without the extension, which stays', async () => {
  await openMenuItem(pt.document.rename, {})

  expect(nameField()).toHaveValue('Leia-me')
  expect(renameDialog().getByText('.txt')).toBeInTheDocument()
})

test('Renomear renames the open document and tells the new name', async () => {
  const renamed = { ...ROOT.documents[0], name: 'Guia.txt' }
  const { calls, user } = await openMenuItem(pt.document.rename, { rename_document: () => renamed })

  await user.clear(nameField())
  await user.type(nameField(), 'Guia')
  await user.click(renameDialog().getByRole('button', { name: pt.document.renameDialog.submit }))

  expect(calls).toContainEqual({ cmd: 'rename_document', args: { id: 'd-readme', newStem: 'Guia' } })
  expect(await screen.findByText('Renomeado para Guia.txt')).toBeInTheDocument()
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
})

test('a name the core refuses shows its reason in the rename dialog', async () => {
  const { user } = await openMenuItem(pt.document.rename, {
    rename_document: () => {
      throw { kind: 'InvalidName', reason: 'ContainsSlash' }
    },
  })

  await user.type(nameField(), '/x')
  await user.click(renameDialog().getByRole('button', { name: pt.document.renameDialog.submit }))

  expect(await renameDialog().findByRole('alert')).toHaveTextContent(pt.errors.InvalidName.ContainsSlash)
})

test('Mover para lixeira sends the open document to the trash and goes back to the Home', async () => {
  const { calls } = await openMenuItem(pt.document.trash, { trash_document: () => null })

  expect(calls).toContainEqual({ cmd: 'trash_document', args: { id: 'd-readme' } })
  expect(await screen.findByText('Leia-me.txt foi para a lixeira')).toBeInTheDocument()
  expect(screen.getByRole('heading', { name: pt.home.title })).toBeInTheDocument()
})

test('Mostrar na pasta asks the core to show the open document in the file manager', async () => {
  const { calls } = await openMenuItem(pt.document.showInFolder, { show_document_in_folder: () => null })

  expect(calls).toContainEqual({ cmd: 'show_document_in_folder', args: { id: 'd-readme' } })
})

test('Copiar arquivo puts the open document file on the clipboard', async () => {
  const { calls } = await openMenuItem(pt.document.copyFile, { copy_document_file: () => null })

  expect(calls).toContainEqual({ cmd: 'copy_document_file', args: { id: 'd-readme' } })
  expect(await screen.findByText(pt.document.copied)).toBeInTheDocument()
})

test('without a clipboard to serve, Copiar arquivo says so', async () => {
  const unavailable = () => {
    throw { kind: 'ClipboardUnavailable' }
  }
  await openMenuItem(pt.document.copyFile, { copy_document_file: unavailable })

  expect(await screen.findByText(pt.errors.ClipboardUnavailable)).toBeInTheDocument()
})

async function openReadme(overrides: Parameters<typeof workspaceCommands>[0]) {
  const calls = mockCommands(workspaceCommands(overrides))
  const user = userEvent.setup()
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByText('Conteúdo do trabalho')
  return { calls, user }
}

test('Ctrl+C copies the file of the selected document', async () => {
  const { calls, user } = await openReadme({ copy_document_file: () => null })

  await user.keyboard('{Control>}c{/Control}')

  expect(calls).toContainEqual({ cmd: 'copy_document_file', args: { id: 'd-readme' } })
})

test('Ctrl+C in a text field copies text, not the file', async () => {
  const { calls, user } = await openReadme({ copy_document_file: () => null })

  await user.click(screen.getByRole('searchbox', { name: pt.sidebar.search }))
  await user.keyboard('{Control>}c{/Control}')

  expect(calls.some(({ cmd }) => cmd === 'copy_document_file')).toBe(false)
})
