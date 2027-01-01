import { emit } from '@tauri-apps/api/event'
import { act, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Format } from '@/lib/bindings/Format'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { pt } from '@/lib/i18n/pt'
import { mockCommands, stubIntersection } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// The covers of the sidebar (Design/specs/03-sidebar.md, "Miniaturas").
function entry(id: string, name: string, format: Format): LibraryDocument {
  const base = { id, name, title: name, format, valid: true, protected: false, size: 1, modifiedAt: 1 }
  const empty = { path: [], section: null, author: null, subjects: [], language: null, documentDate: null, project: null, openedAt: null, progress: null }
  return { ...empty, ...base }
}

const BOOK = entry('d-book', 'Livro.epub', 'epub')
const SCAN = entry('d-v3', 'Trabalho v3.pdf', 'pdf')
const PHOTO = entry('d-photo', 'Foto.png', 'png')

const commands = {
  query_library: () => ({ documents: [BOOK, SCAN, PHOTO] }),
  get_favorites: () => [
    { id: 'fav-1', name: 'Faculdade', target: { kind: 'Project', path: [70] } },
    { id: 'fav-2', name: BOOK.name, target: { kind: 'Document', id: BOOK.id }, format: 'epub' },
  ],
  get_recent_documents: () => [{ id: SCAN.id, name: SCAN.name, project: null, size: 1, openedAt: 1 }],
  search_documents: () => [{ id: PHOTO.id, name: PHOTO.name, format: 'png', path: [] }],
  document_cover: () => new Uint8Array([0xff, 0xd8]).buffer,
}

beforeEach(() => {
  stubIntersection(true)
  let blobs = 0
  Object.assign(URL, { createObjectURL: vi.fn(() => `blob:cover-${++blobs}`), revokeObjectURL: vi.fn() })
})

async function renderApp(overrides: Parameters<typeof mockCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands({ ...commands, ...overrides }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await sidebar.findByRole('button', { name: 'Leia-me.txt' })
  return { calls, sidebar, user: userEvent.setup() }
}

type Sidebar = Awaited<ReturnType<typeof renderApp>>['sidebar']

const row = (sidebar: Sidebar, section: string, name: string) => within(sidebar.getByRole('region', { name: section })).getByRole('button', { name }).parentElement as HTMLElement

const coverOf = (element: HTMLElement) =>
  waitFor(() => {
    const image = element.querySelector('img')
    expect(image).toHaveAttribute('src', expect.stringMatching(/^blob:/))
    return image
  })

test('favorites, recents and search results show the cover of the document', async () => {
  const { sidebar, user } = await renderApp()

  await coverOf(row(sidebar, pt.sidebar.favorites.title, BOOK.name))
  await coverOf(row(sidebar, pt.sidebar.recents, SCAN.name))

  await user.type(sidebar.getByRole('searchbox', { name: pt.sidebar.search }), 'foto')
  await sidebar.findByRole('button', { name: PHOTO.name })
  expect(await coverOf(row(sidebar, pt.sidebar.searchResults.title, PHOTO.name))).toBeInTheDocument()
})

test('a pinned folder keeps the folder icon', async () => {
  const { sidebar } = await renderApp()
  await coverOf(row(sidebar, pt.sidebar.favorites.title, BOOK.name))

  const folder = row(sidebar, pt.sidebar.favorites.title, 'Faculdade')

  expect(folder.querySelector('svg')).toHaveClass('lucide-folder')
  expect(folder.querySelector('img')).toBeNull()
})

test('switching between grid and list does not ask for the covers again', async () => {
  const { calls, user } = await renderApp()
  const main = within(screen.getByRole('main'))
  const asked = () => calls.filter(({ cmd }) => cmd === 'document_cover').map(({ args }) => (args as { id: string }).id)
  const shown = () => waitFor(() => expect(main.getByRole('list', { name: pt.library.all }).querySelectorAll('img')).toHaveLength(3))
  await shown()

  await user.click(main.getByRole('button', { name: pt.library.showAsList }))
  await shown()
  await user.click(main.getByRole('button', { name: pt.library.showAsGrid }))
  await shown()
  await act(async () => {})

  expect(asked().sort()).toEqual([BOOK.id, PHOTO.id, SCAN.id])
})

test.each([
  ['nothing was listed', []],
  ['an old list lacks it', [BOOK]],
])('a recent document shows the template of its format when the library failed (%s)', async (_, listed) => {
  let failed = listed.length === 0
  const query_library = () => {
    if (failed) throw { kind: 'NoWorkspaceOpen' }
    return { documents: listed }
  }
  const recent = { id: 'd-csv', name: 'Notas.csv', project: null, format: 'csv', size: 1, openedAt: 1 }
  const { sidebar, calls } = await renderApp({ query_library, get_recent_documents: () => [recent] })
  await waitFor(() => expect(calls.some(({ cmd }) => cmd === 'query_library')).toBe(true))
  failed = true
  await act(() => emit('library-changed'))

  await waitFor(() => expect(row(sidebar, pt.sidebar.recents, recent.name).querySelector('rect.fill-cover-csv')).not.toBeNull())
})
