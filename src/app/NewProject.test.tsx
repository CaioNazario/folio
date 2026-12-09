import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// "Novo projeto" on the Home (Design/specs/04-home.md, "Ações rápidas").

async function openDialog(createProject: (args: unknown) => unknown) {
  const calls = mockCommands(workspaceCommands({ create_project: createProject }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  const user = userEvent.setup()
  await user.click(screen.getByRole('button', { name: new RegExp(pt.home.actions.newProject.title) }))
  const dialog = within(await screen.findByRole('dialog', { name: pt.projects.new.title }))
  return { calls, user, dialog }
}

test('the Novo projeto card creates the project with the typed name', async () => {
  const { calls, user, dialog } = await openDialog(() => [84, 67, 67])

  await user.type(dialog.getByRole('textbox', { name: pt.projects.new.name }), 'TCC')
  await user.click(dialog.getByRole('button', { name: pt.projects.new.create }))

  expect(calls).toContainEqual({ cmd: 'create_project', args: { name: 'TCC' } })
  expect(await screen.findByText('Projeto TCC criado')).toBeInTheDocument()
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
})

test('a name the core refuses shows its reason and keeps the dialog open', async () => {
  const { user, dialog } = await openDialog(() => {
    throw { kind: 'AlreadyExists', path: '/home/ana/Folio/TCC', name: 'TCC' }
  })

  await user.type(dialog.getByRole('textbox', { name: pt.projects.new.name }), 'TCC')
  await user.click(dialog.getByRole('button', { name: pt.projects.new.create }))

  expect(await dialog.findByRole('alert')).toHaveTextContent('Já existe um item com o nome TCC')
  expect(screen.getByRole('dialog', { name: pt.projects.new.title })).toBeInTheDocument()
})

test('Criar waits for a name', async () => {
  const { dialog } = await openDialog(() => [84])

  expect(dialog.getByRole('button', { name: pt.projects.new.create })).toBeDisabled()
})
