import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test, vi } from 'vitest'
import * as sorting from '@/features/library/sortDocuments'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import * as sidebar from '@/features/sidebar/components/BrowseSections'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

vi.mock('@/features/library/sortDocuments', { spy: true })
vi.mock('@/features/sidebar/components/BrowseSections', { spy: true })

// What a key costs: the Shell, its sidebar and the sorting stay out of it.
test('typing does not render the sidebar or sort the list again', async () => {
  mockCommands(workspaceCommands({ query_library: () => ({ documents: [] }) }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const field = await screen.findByRole('searchbox', { name: pt.library.search })
  await screen.findByText(pt.library.empty)
  const user = userEvent.setup()
  await user.type(field, 'm')
  await screen.findByRole('heading', { name: '0 resultados' })
  expect(sidebar.BrowseSections).toHaveBeenCalled()
  expect(sorting.sortedDocuments).toHaveBeenCalled()
  vi.mocked(sidebar.BrowseSections).mockClear()
  vi.mocked(sorting.sortedDocuments).mockClear()

  await user.type(field, 'oby')

  expect(field).toHaveValue('moby')
  expect(sidebar.BrowseSections).not.toHaveBeenCalled()
  expect(sorting.sortedDocuments).not.toHaveBeenCalled()
})
