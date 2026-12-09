import { screen } from '@testing-library/react'
import { expect, test, vi } from 'vitest'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, renderWithProviders } from '@/test-utils'
import { WorkspaceGate } from './WorkspaceGate'

vi.mock('@/lib/platform', () => ({ canPickFolders: () => false }))

const DEFAULT_DIR = '/storage/emulated/0/Android/data/com.example.folio/files/Documents/Folio'

test('on android the first run hides the path and explains that imported documents are copies', async () => {
  mockCommands({ open_last_workspace: () => false, get_default_workspace_dir: () => DEFAULT_DIR })
  renderWithProviders(<WorkspaceGate><p>workspace aberto</p></WorkspaceGate>)

  expect(await screen.findByText(pt.workspace.setup.appFolder)).toBeInTheDocument()
  expect(screen.queryByText(DEFAULT_DIR)).not.toBeInTheDocument()
})

test('on android the first run describes the app folder instead of a folder on disk', async () => {
  mockCommands({ open_last_workspace: () => false, get_default_workspace_dir: () => DEFAULT_DIR })
  renderWithProviders(<WorkspaceGate><p>workspace aberto</p></WorkspaceGate>)

  expect(await screen.findByText(pt.workspace.setup.descriptionApp)).toBeInTheDocument()
  expect(screen.queryByText(pt.workspace.setup.description)).not.toBeInTheDocument()
})
