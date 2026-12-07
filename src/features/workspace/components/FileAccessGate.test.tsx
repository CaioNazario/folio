import { screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, renderWithProviders } from '@/test-utils'
import { FileAccessGate } from './FileAccessGate'

function renderAccess(commands: Record<string, (args: unknown) => unknown>) {
  const calls = mockCommands(commands)
  renderWithProviders(
    <FileAccessGate>
      <p>workspace</p>
    </FileAccessGate>,
  )
  return { calls, user: userEvent.setup() }
}

test('without file access the screen asks for it before the workspace', async () => {
  renderAccess({ get_storage_access: () => 'Denied' })

  expect(await screen.findByRole('heading', { name: pt.workspace.access.title })).toBeInTheDocument()
  expect(screen.queryByText('workspace')).not.toBeInTheDocument()
})

test('not now goes on to the private workspace without asking the system', async () => {
  const { calls, user } = renderAccess({ get_storage_access: () => 'Denied' })
  await user.click(await screen.findByRole('button', { name: pt.workspace.access.notNow }))

  expect(await screen.findByText('workspace')).toBeInTheDocument()
  expect(calls.map((call) => call.cmd)).not.toContain('request_storage_access')
  expect(calls.map((call) => call.cmd)).not.toContain('migrate_to_public_workspace')
})

test('allow asks the system and moves the workspace once access is granted', async () => {
  const { calls, user } = renderAccess({
    get_storage_access: () => 'Denied',
    request_storage_access: () => 'Granted',
    migrate_to_public_workspace: () => 'Moved',
  })
  await user.click(await screen.findByRole('button', { name: pt.workspace.access.allow }))

  expect(await screen.findByText('workspace')).toBeInTheDocument()
  expect(calls.map((call) => call.cmd)).toEqual([
    'get_storage_access',
    'request_storage_access',
    'migrate_to_public_workspace',
  ])
})

test('access refused in the system keeps the screen with a notice', async () => {
  const { user } = renderAccess({ get_storage_access: () => 'Denied', request_storage_access: () => 'Denied' })
  await user.click(await screen.findByRole('button', { name: pt.workspace.access.allow }))

  expect(await screen.findByText(pt.workspace.access.notGranted)).toBeInTheDocument()
  expect(screen.queryByText('workspace')).not.toBeInTheDocument()
})

test('a failed move says the documents stayed and offers to try again', async () => {
  const { user } = renderAccess({
    get_storage_access: () => 'Granted',
    migrate_to_public_workspace: () => {
      throw { kind: 'NoAtomicSupport', path: '/storage/emulated/0/Documents/Folio' }
    },
  })

  expect(await screen.findByRole('alert')).toHaveTextContent(pt.workspace.access.moveFailed)
  await user.click(screen.getByRole('button', { name: pt.workspace.retry }))
  expect(await screen.findByRole('alert')).toBeInTheDocument()
})

test('desktop and older android go straight to the workspace', async () => {
  renderAccess({ get_storage_access: () => 'Unsupported' })

  expect(await screen.findByText('workspace')).toBeInTheDocument()
})
