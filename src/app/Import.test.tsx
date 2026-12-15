import { emit } from '@tauri-apps/api/event'
import { act, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { ImportReport } from '@/lib/bindings/ImportReport'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { FACULDADE_CONTENTS, ROOT, workspaceCommands } from './fixtures'

// The import (specs/09-entrada.md, "Importação"): by the file picker or by
// dropping files on the window, then the destination.

const TCC = [70, 47, 84]
const AULA: Document = { id: 'd-aula', path: [1], name: 'Aula.txt', format: 'txt', valid: true, protected: false, size: 10, modifiedAt: 0, createdAt: null }
const DESTINATIONS = {
  get_destinations: () => [
    { path: [70], name: 'Faculdade', kind: 'Folder', icon: null },
    { path: TCC, name: 'TCC', kind: 'Folder', icon: null },
  ],
  get_last_destination: () => null,
}
const report = (values: Partial<ImportReport>): ImportReport => ({ imported: [], skipped: 0, unreadable: 0, alreadyInWorkspace: [], ...values })

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands({ ...DESTINATIONS, ...overrides }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  return { calls, user: userEvent.setup() }
}

const importButton = () => screen.getByRole('button', { name: pt.sidebar.import })
const dialog = () => screen.findByRole('dialog', { name: pt.import.title })

async function importInto(label: string, overrides: Parameters<typeof workspaceCommands>[0]) {
  const app = await renderApp({ 'plugin:dialog|open': () => ['/media/pen/Aula.txt'], ...overrides })
  await app.user.click(importButton())
  await app.user.click(within(await dialog()).getByRole('button', { name: label }))
  return app
}

test('importing by the picker copies the files into the chosen folder', async () => {
  const { calls } = await importInto('Faculdade/TCC', { import_documents: () => report({ imported: [AULA] }) })

  expect(calls).toContainEqual({ cmd: 'import_documents', args: { sources: ['/media/pen/Aula.txt'], dest: TCC } })
  expect(await screen.findByText('Importado para Faculdade/TCC')).toBeInTheDocument()
})

test('the picker offers every format the Folio reads', async () => {
  const { calls, user } = await renderApp({ 'plugin:dialog|open': () => null })
  await user.click(importButton())

  const picker = calls.find(({ cmd }) => cmd === 'plugin:dialog|open')
  const [filter] = (picker?.args as { options: { filters: { extensions: string[] }[] } }).options.filters
  const all = ['pdf', 'docx', 'md', 'markdown', 'txt', 'csv', 'tsv', 'jpg', 'jpeg', 'png', 'xlsx', 'ods', 'epub', 'rtf', 'odt']
  expect(filter.extensions).toEqual(all)
})

test('a single imported document opens in the Reader', async () => {
  const { calls } = await importInto('Faculdade', { import_documents: () => report({ imported: [AULA] }) })

  await screen.findByText('Importado para Faculdade')
  expect(calls).toContainEqual({ cmd: 'open_document', args: { id: 'd-aula' } })
})

test('the toast tells what was ignored and what was already in the workspace', async () => {
  await importInto('Faculdade', { import_documents: () => report({ skipped: 2, alreadyInWorkspace: [[1]] }) })

  const text = '2 arquivos ignorados: o Folio não abre esse formato · Este documento já está no workspace'
  expect(await screen.findByText(text)).toBeInTheDocument()
})

test('an import that left files out shows the red dot of an error', async () => {
  await importInto('Faculdade', { import_documents: () => report({ skipped: 1 }) })

  await screen.findByText('1 arquivo ignorado: o Folio não abre esse formato')
  expect(screen.getByRole('status').firstElementChild).toHaveAttribute('data-tone', 'error')
})

test('files without access get their own error toast, apart from other formats', async () => {
  await importInto('Faculdade', { import_documents: () => report({ skipped: 1, unreadable: 2 }) })

  const text =
    '1 arquivo ignorado: o Folio não abre esse formato · 2 arquivos sem acesso: o app de origem não deixou o Folio ler'
  expect(await screen.findByText(text)).toBeInTheDocument()
  expect(screen.getByRole('status').firstElementChild).toHaveAttribute('data-tone', 'error')
})

test('a picker that fails to open shows an error toast', async () => {
  const app = await renderApp({
    'plugin:dialog|open': () => {
      throw 'Picker unavailable'
    },
  })

  await app.user.click(importButton())

  expect(await screen.findByText(pt.common.pickerFailed)).toBeInTheDocument()
})

test('a file already in the workspace is selected in the tree, its folder opened', async () => {
  const v3 = [70, 47, 86]
  const faculdade = { ...FACULDADE_CONTENTS, documents: [{ ...FACULDADE_CONTENTS.documents[0], path: v3 }] }
  const listDir = (args: unknown) => ((args as { parent: number[] | null }).parent ? faculdade : ROOT)
  await importInto('Faculdade', { import_documents: () => report({ alreadyInWorkspace: [v3] }), list_dir: listDir })

  const sidebar = within(screen.getByRole('complementary', { name: pt.shell.sidebar }))
  const projects = within(sidebar.getByRole('region', { name: pt.sidebar.projects }))
  const row = await projects.findByRole('button', { name: 'Trabalho v3.txt' })
  expect(row).toHaveAttribute('aria-current', 'page')
})

test('cancelling the picker imports nothing', async () => {
  const { calls, user } = await renderApp({ 'plugin:dialog|open': () => null })
  await user.click(importButton())

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  expect(calls.map(({ cmd }) => cmd)).not.toContain('import_documents')
})

// jsdom has no layout: the element under the drop point is given.
function dropOn(element: Element | null) {
  document.elementFromPoint = vi.fn(() => element)
  return act(() => emit('tauri://drag-drop', { paths: ['/media/pen/Aula.txt'], position: { x: 10, y: 10 } }))
}

test('files dropped on the window ask for the destination', async () => {
  const { calls, user } = await renderApp({ import_documents: () => report({ imported: [AULA] }) })
  await dropOn(document.body)
  await user.click(within(await dialog()).getByRole('button', { name: 'Faculdade' }))

  expect(calls).toContainEqual({ cmd: 'import_documents', args: { sources: ['/media/pen/Aula.txt'], dest: [70] } })
})

test('files dropped on a project of the tree go straight into it', async () => {
  const { calls } = await renderApp({ import_documents: () => report({ imported: [AULA] }) })
  const sidebar = within(screen.getByRole('complementary', { name: pt.shell.sidebar }))
  const projects = within(sidebar.getByRole('region', { name: pt.sidebar.projects }))
  await dropOn(projects.getByRole('button', { name: 'Faculdade' }))

  expect(await screen.findByText('Importado para Faculdade')).toBeInTheDocument()
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'import_documents', args: { sources: ['/media/pen/Aula.txt'], dest: [70] } })
})
