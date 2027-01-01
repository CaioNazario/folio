import { render, screen } from '@testing-library/react'
import { expect, test, vi } from 'vitest'
import { pt } from '@/lib/i18n/pt'
import { NEW_PLACE } from '../gridPlace'
import { LibraryHome } from './LibraryHome'

const library = { documents: [], failed: false, scanning: false, scroll: { current: NEW_PLACE }, refresh: vi.fn(), retry: vi.fn() }
const documentMenu = { onRename: vi.fn(), onShowInFolder: vi.fn(), onCopyFile: vi.fn(), onProperties: vi.fn(), onTrash: vi.fn() }
const actions = { onOpenDocument: vi.fn(), onConvert: vi.fn(), onNewProject: vi.fn() }

test('an empty workspace shows the home without documents or projects', () => {
  render(<LibraryHome library={library} documentMenu={documentMenu} actions={actions} />)

  expect(screen.getByRole('heading', { name: pt.home.title, level: 1 })).toBeInTheDocument()
  expect(screen.queryByRole('list')).not.toBeInTheDocument()
  expect(screen.queryByRole('region')).not.toBeInTheDocument()
})
