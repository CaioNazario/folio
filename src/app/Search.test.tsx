import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// The name search of the sidebar (Design/specs/03-sidebar.md, "Busca";
// specs/06-busca-favoritos-recentes.md).

const bytes = (text: string) => [...new TextEncoder().encode(text)]
const V3: Document = { id: 'd-v3', path: bytes('Faculdade/Trabalho v3.txt'), name: 'Trabalho v3.txt', format: 'txt', valid: true, protected: false, size: 1, modifiedAt: 0, createdAt: null }

async function renderApp(found: Document[] = [V3]) {
  const calls = mockCommands(workspaceCommands({ search_documents: () => found }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await sidebar.findByRole('button', { name: 'Leia-me.txt' })
  return { calls, sidebar, user: userEvent.setup(), field: sidebar.getByRole('searchbox', { name: pt.sidebar.search }) }
}

const results = (sidebar: ReturnType<typeof within>) => within(sidebar.getByRole('region', { name: pt.sidebar.searchResults.title }))

test('typing searches by name and lists the results with where they are', async () => {
  const { calls, sidebar, user, field } = await renderApp()

  await user.type(field, 'trab')

  expect(await results(sidebar).findByRole('button', { name: 'Trabalho v3.txt' })).toBeInTheDocument()
  expect(results(sidebar).getByText('Faculdade')).toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'search_documents', args: { text: 'trab', formats: [] } })
  expect(sidebar.queryByRole('region', { name: pt.sidebar.projects })).toBeNull()
})

test('a format filter narrows the search', async () => {
  const { calls, sidebar, user, field } = await renderApp()
  await user.type(field, 'trab')
  await results(sidebar).findByRole('button', { name: 'Trabalho v3.txt' })

  await user.click(sidebar.getByRole('button', { name: 'pdf' }))

  await waitFor(() => expect(calls).toContainEqual({ cmd: 'search_documents', args: { text: 'trab', formats: ['pdf'] } }))
})

test('the format filters include spreadsheets, epub, rtf and odt', async () => {
  const { sidebar, user, field } = await renderApp()
  await user.type(field, 'trab')
  await results(sidebar).findByRole('button', { name: 'Trabalho v3.txt' })

  for (const format of ['xlsx', 'ods', 'epub', 'rtf', 'odt']) expect(sidebar.getByRole('button', { name: format })).toBeInTheDocument()
})

test('a search with no match says so', async () => {
  const { sidebar, user, field } = await renderApp([])

  await user.type(field, 'xyz')

  expect(await results(sidebar).findByText(pt.sidebar.searchResults.empty)).toBeInTheDocument()
})

test('Esc clears the search and brings the sections back', async () => {
  const { sidebar, user, field } = await renderApp()
  await user.type(field, 'trab')
  await results(sidebar).findByRole('button', { name: 'Trabalho v3.txt' })

  await user.keyboard('{Escape}')

  expect(field).toHaveValue('')
  expect(sidebar.getByRole('region', { name: pt.sidebar.projects })).toBeInTheDocument()
})

test('Enter opens the first result', async () => {
  const { calls, sidebar, user, field } = await renderApp()
  await user.type(field, 'trab')
  await results(sidebar).findByRole('button', { name: 'Trabalho v3.txt' })

  await user.keyboard('{Enter}')

  expect(calls).toContainEqual({ cmd: 'open_document', args: { id: 'd-v3' } })
})
