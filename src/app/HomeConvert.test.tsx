import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// "Converter arquivo" on the Home (Design/specs/04-home.md, "Ações rápidas").

async function openPicker(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands({ convert_document: () => 1, ...overrides }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  const user = userEvent.setup()
  await user.click(screen.getByRole('button', { name: new RegExp(pt.home.actions.convert.title) }))
  const dialog = within(await screen.findByRole('dialog', { name: pt.conversion.picker.title }))
  return { calls, user, dialog }
}

const contents = (dialog: ReturnType<typeof within>) => within(dialog.getByRole('list', { name: pt.conversion.picker.contents }))

test('the card opens the workspace root, folders and documents', async () => {
  const { dialog } = await openPicker()

  expect(await contents(dialog).findByRole('button', { name: 'Faculdade' })).toBeInTheDocument()
  expect(contents(dialog).getByRole('button', { name: /Leia-me\.txt/ })).toBeInTheDocument()
})

test('a folder opens, and the path goes back to the root', async () => {
  const { user, dialog } = await openPicker()

  await user.click(await contents(dialog).findByRole('button', { name: 'Faculdade' }))
  expect(await contents(dialog).findByRole('button', { name: /Trabalho v3\.txt/ })).toBeInTheDocument()

  await user.click(dialog.getByRole('button', { name: pt.conversion.picker.root }))
  expect(await contents(dialog).findByRole('button', { name: /Leia-me\.txt/ })).toBeInTheDocument()
})

test('Voltar goes up one folder, and is not there at the root', async () => {
  const { user, dialog } = await openPicker()
  expect(dialog.queryByRole('button', { name: pt.conversion.picker.up })).toBeNull()

  await user.click(await contents(dialog).findByRole('button', { name: 'Faculdade' }))
  await user.click(await dialog.findByRole('button', { name: pt.conversion.picker.up }))

  expect(await contents(dialog).findByRole('button', { name: /Leia-me\.txt/ })).toBeInTheDocument()
})

test('a document and a format convert it next to the original', async () => {
  const { calls, user, dialog } = await openPicker()

  await user.click(await contents(dialog).findByRole('button', { name: 'Faculdade' }))
  await user.click(await contents(dialog).findByRole('button', { name: /Trabalho v3\.txt/ }))
  await user.click(await dialog.findByRole('button', { name: pt.document.formats.pdf }))

  expect(calls).toContainEqual({ cmd: 'convert_document', args: { id: 'd-v3', target: 'pdf', password: null } })
  expect(screen.queryByRole('dialog', { name: pt.conversion.picker.title })).not.toBeInTheDocument()
})

test('a protected document asks its password before converting', async () => {
  const protectedView = (args: unknown) => ({
    document: { id: (args as { id: string }).id, path: [1], name: 'Leia-me.txt', format: 'txt', valid: true, protected: true, size: 1, modifiedAt: 0, createdAt: null },
    folders: [],
    derived: false,
    conversionTargets: ['pdf'],
    position: null,
  })
  const { calls, user, dialog } = await openPicker({ open_document: protectedView })

  await user.click(await contents(dialog).findByRole('button', { name: /Leia-me\.txt/ }))
  await user.click(await dialog.findByRole('button', { name: pt.document.formats.pdf }))

  expect(await screen.findByRole('dialog', { name: pt.conversion.protected.title })).toBeInTheDocument()
  expect(calls.some(({ cmd }) => cmd === 'convert_document')).toBe(false)
})
