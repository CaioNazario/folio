import { emit } from '@tauri-apps/api/event'
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeAll, expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { openDocx as openDocxEngine } from '@/features/document/docx/docxEngine'
import { resolvePageStart } from '@/features/document/paged/pageStart'
import { openPdf } from '@/features/document/pdf/pdfEngine'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// pdf.js and docx-preview do not run in jsdom.
vi.mock('@/features/document/pdf/pdfEngine', () => ({
  openPdf: vi.fn(() => ({ turn: vi.fn(), setZoom: vi.fn(), setWholePage: vi.fn(), close: vi.fn() })),
}))
vi.mock('@/features/document/docx/docxEngine', () => ({
  openDocx: vi.fn(() => ({ turn: vi.fn(), setZoom: vi.fn(), setWholePage: vi.fn(), close: vi.fn() })),
}))

// The PDF and DOCX displays are lazy chunks: the first import of each one
// transforms its modules, which under load took longer than the 1 s of a
// findBy or waitFor. Loading them up front keeps that cost out of the tests.
beforeAll(async () => {
  await Promise.all([
    import('@/features/document/components/PdfDisplay'),
    import('@/features/document/components/DocxDisplay'),
  ])
})

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands(overrides))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  return { calls, user: userEvent.setup() }
}

const sidebar = () => screen.getByRole('complementary', { name: pt.shell.sidebar })
const section = (name: string) => within(sidebar()).getByRole('region', { name })
const projects = () => section(pt.sidebar.projects)
const home = () => within(screen.getByRole('main'))

test('loads the tree, favorites, recents and footer of the open workspace', async () => {
  await renderApp()

  expect(within(projects()).getByRole('button', { name: 'Faculdade' })).toBeInTheDocument()
  expect(within(projects()).getByRole('button', { name: 'Leia-me.txt' })).toBeInTheDocument()
  expect(within(section(pt.sidebar.favorites.title)).getByRole('button', { name: 'Faculdade' })).toBeInTheDocument()
  expect(within(section(pt.sidebar.recents)).getByRole('button', { name: 'Trabalho v3.txt' })).toBeInTheDocument()
  expect(screen.getByText('~/Documentos/Folio')).toBeInTheDocument()
})

test('a pinned document the library failed to list shows the template of its format', async () => {
  const pinned = (id: string, name: string, format: string) => ({ id, name, target: { kind: 'Document', id }, format })
  const favorites = [pinned('d-csv', 'Notas.csv', 'csv'), pinned('d-md', 'Fichamento.md', 'md'), pinned('d-txt', 'Leia.txt', 'txt')]
  const query_library = () => {
    throw { kind: 'NoWorkspaceOpen' }
  }
  await renderApp({ get_favorites: () => favorites, query_library })

  const row = (name: string) => within(section(pt.sidebar.favorites.title)).getByRole('button', { name }).parentElement as HTMLElement
  await waitFor(() => expect(row('Notas.csv').querySelector('rect.fill-cover-csv')).not.toBeNull())
  expect(row('Fichamento.md').querySelector('text')).toHaveTextContent('# Fichamento.md')
  expect(row('Leia.txt').querySelector('svg')).not.toBeNull()
  expect(row('Leia.txt').querySelector('text')).toBeNull()
})

test('a pinned document the library does not list keeps the box of its cover empty', async () => {
  const pinned = (id: string, name: string, format: string) => ({ id, name, target: { kind: 'Document', id }, format })
  await renderApp({ get_favorites: () => [pinned('d-xlsx', 'Notas.xlsx', 'xlsx')] })

  const row = within(section(pt.sidebar.favorites.title)).getByRole('button', { name: 'Notas.xlsx' }).parentElement
  const box = row?.querySelector('[aria-hidden="true"]')
  expect(box).toBeEmptyDOMElement()
  expect(box).toHaveClass('h-[34px]', 'w-6')
})

test('a folder loads its documents when opened', async () => {
  const { calls, user } = await renderApp()
  await user.click(within(projects()).getByRole('button', { name: 'Faculdade' }))

  expect(await within(projects()).findByRole('button', { name: 'Referências.md' })).toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'list_dir', args: { parent: [70] } })
})

test('a pinned folder opens its project in the tree', async () => {
  const { user } = await renderApp()
  await user.click(within(section(pt.sidebar.favorites.title)).getByRole('button', { name: 'Faculdade' }))

  expect(within(projects()).getByRole('button', { name: 'Faculdade' })).toHaveAttribute('aria-expanded', 'true')
})

test('pinning a document toggles it and reloads the favorites', async () => {
  const { calls, user } = await renderApp()
  await user.click(within(projects()).getByRole('button', { name: pt.sidebar.pin.add }))

  expect(calls).toContainEqual({ cmd: 'toggle_favorite_document', args: { id: 'd-readme' } })
  expect(calls.filter((call) => call.cmd === 'get_favorites')).toHaveLength(2)
})

test('opening a text document shows it and records the opening', async () => {
  const { calls, user } = await renderApp()
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))

  expect(await screen.findByText('Conteúdo do trabalho')).toBeInTheDocument()
  expect(screen.getByRole('heading', { name: 'Leia-me.txt' })).toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'record_opened', args: { id: 'd-readme' } })
})

test('a document gone from disk shows the not found state', async () => {
  const { user } = await renderApp({
    get_text_content: () => {
      throw { kind: 'DocumentNotFound', id: 'd-readme' }
    },
  })
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))

  expect(await screen.findByText(pt.errors.DocumentNotFound)).toBeInTheDocument()
})

test('a document gone from disk reloads the sidebar', async () => {
  const { calls, user } = await renderApp({
    get_text_content: () => {
      throw { kind: 'DocumentNotFound', id: 'd-readme' }
    },
  })
  const count = (cmd: string) => calls.filter((call) => call.cmd === cmd).length
  const before = ['list_dir', 'get_favorites', 'get_recent_documents', 'get_workspace_summary'].map(count)
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByText(pt.errors.DocumentNotFound)

  await waitFor(() => expect(['list_dir', 'get_favorites', 'get_recent_documents', 'get_workspace_summary'].map(count)).toEqual(before.map((n) => n + 1)))
})

async function openReferences(user: ReturnType<typeof userEvent.setup>) {
  await user.click(within(projects()).getByRole('button', { name: 'Faculdade' }))
  await user.click(await screen.findByRole('button', { name: 'Referências.md' }))
  return screen.findByRole('heading', { name: 'Referências', level: 1 })
}

test('a markdown document shows its html under its name, without the folder', async () => {
  const { user } = await renderApp()
  await openReferences(user)

  const header = within(screen.getByTestId('header-bar'))
  expect(header.getByRole('heading', { name: 'Referências.md' })).toBeInTheDocument()
  expect(header.queryByText(/Faculdade/)).not.toBeInTheDocument()
})

test('an image the core could not show gets a label in the active language', async () => {
  const { user } = await renderApp()
  await openReferences(user)

  expect(screen.getByText(/diagrama/)).toHaveAttribute('data-label', pt.document.image.remote)
})

async function clickExternalLink(user: ReturnType<typeof userEvent.setup>) {
  await openReferences(user)
  await user.click(screen.getByRole('link', { name: 'site' }))
}

const PROMPT = {
  title: pt.document.externalLink.title,
  body: pt.document.externalLink.body,
  open: pt.document.externalLink.open,
  cancel: pt.document.externalLink.cancel,
}

test('clicking an external link sends it to the backend with the translated prompt', async () => {
  const { calls, user } = await renderApp()
  await clickExternalLink(user)

  const args = { id: 'd-ref', href: 'https://example.org', prompt: PROMPT }
  await waitFor(() => expect(calls).toContainEqual({ cmd: 'open_external_link', args }))
  expect(calls).not.toContainEqual(expect.objectContaining({ cmd: expect.stringMatching(/^plugin:opener/) }))
})

test('an external link no longer opens an in-app dialog', async () => {
  const { calls, user } = await renderApp()
  await clickExternalLink(user)

  await waitFor(() => expect(calls).toContainEqual(expect.objectContaining({ cmd: 'open_external_link' })))
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
})

test('a link to another document opens it', async () => {
  const { user } = await renderApp()
  await openReferences(user)
  await user.click(screen.getByRole('link', { name: 'leia' }))

  expect(await screen.findByText('Conteúdo do trabalho')).toBeInTheDocument()
})

test('a link to a file Folio does not open shows a toast', async () => {
  const { user } = await renderApp()
  await openReferences(user)
  await user.click(screen.getByRole('link', { name: 'planilha' }))

  expect(await screen.findByText(pt.document.linkUnsupported)).toBeInTheDocument()
})

const DOCX_ROOT = { folders: [], documents: [{ ...ROOT.documents[0], id: 'd-docx', name: 'Trabalho.docx', format: 'docx' }] }

async function openDocx(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const app = await renderApp({ list_dir: () => DOCX_ROOT, ...overrides })
  await app.user.click(within(projects()).getByRole('button', { name: 'Trabalho.docx' }))
  return app
}

// The core refuses a protected DOCX without its password, and a wrong one.
function protectedDocx(args: unknown) {
  const { id, password } = args as { id: string; password: string | null }
  throw { kind: password === null ? 'PasswordRequired' : 'WrongPassword', id }
}

test('loads the docx bytes for a docx document', async () => {
  const { calls } = await openDocx()

  await waitFor(() => expect(openDocxEngine).toHaveBeenCalled())
  expect(calls).toContainEqual({ cmd: 'get_document_bytes', args: { id: 'd-docx', password: null } })
})

test('asks for the password on the stage when the docx is protected', async () => {
  await openDocx({ get_document_bytes: protectedDocx })

  expect(await screen.findByLabelText(pt.document.password.label)).toBeInTheDocument()
  expect(screen.getByText(pt.errors.PasswordRequired)).toBeInTheDocument()
})

test('shows the size limit on the stage when the docx is too large', async () => {
  await openDocx({
    get_document_bytes: () => {
      throw { kind: 'TooLarge', limit: 134217728 }
    },
  })

  expect(await screen.findByText('Este documento é grande demais para o Folio abrir (máximo de 128 MB)')).toBeInTheDocument()
})

test('sends the password with the bytes request and shows the wrong password error', async () => {
  const { calls, user } = await openDocx({ get_document_bytes: protectedDocx })
  await user.type(await screen.findByLabelText(pt.document.password.label), 'segredo')
  await user.click(screen.getByRole('button', { name: pt.document.password.open }))

  await waitFor(() => expect(screen.getByLabelText(pt.document.password.label)).toHaveAttribute('aria-invalid', 'true'))
  expect(screen.getByText(pt.errors.WrongPassword)).toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'get_document_bytes', args: { id: 'd-docx', password: 'segredo' } })
})

test('loads the pdf bytes for a pdf document', async () => {
  const { calls, user } = await renderApp({ list_dir: () => ({ folders: [], documents: [{ ...ROOT.documents[0], id: 'd-pdf', name: 'Artigo.pdf', format: 'pdf' }] }) })
  await user.click(within(projects()).getByRole('button', { name: 'Artigo.pdf' }))

  await waitFor(() => expect(openPdf).toHaveBeenCalled())
  expect(calls).toContainEqual({ cmd: 'get_document_bytes', args: { id: 'd-pdf', password: null } })
  expect(calls).toContainEqual({ cmd: 'record_opened', args: { id: 'd-pdf' } })
})

test('saves the scroll position when another document opens', async () => {
  const { calls, user } = await renderApp()
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))
  fireEvent.scroll(await screen.findByRole('article'))
  await openReferences(user)

  expect(calls).toContainEqual({ cmd: 'save_position', args: { id: 'd-readme', position: { kind: 'Scroll', fraction: 0 } } })
})

test('reloads the sidebar when a scan finishes', async () => {
  const { calls } = await renderApp()
  const before = calls.filter((call) => call.cmd === 'get_workspace_summary').length
  await act(() => emit('scan-finished'))

  expect(calls.filter((call) => call.cmd === 'get_workspace_summary')).toHaveLength(before + 1)
})

const LIBRARY_WORK = { id: 'd-v3', path: [1], name: 'Trabalho v3.txt', title: 'Trabalho v3', format: 'txt', valid: true, protected: false, size: 43008, modifiedAt: Date.UTC(2024, 5, 1), section: null, author: null, subjects: [], language: null, documentDate: null, project: 'Faculdade', openedAt: null, progress: null }
const withLibrary = { query_library: () => ({ documents: [LIBRARY_WORK] }) }
const libraryWork = async () => within(await home().findByRole('list', { name: pt.library.all })).getByRole('button', { name: /^Trabalho v3/ })

test('shows the home when no document is open', async () => {
  await renderApp()

  expect(home().getByRole('heading', { name: pt.home.title, level: 1 })).toBeInTheDocument()
  expect(home().getByRole('button', { name: pt.document.convert })).toBeInTheDocument()
  expect(home().getByRole('button', { name: pt.home.actions.newProject.title })).toBeInTheDocument()
})

test('the home lists the documents with author, format and year', async () => {
  await renderApp(withLibrary)
  const work = await libraryWork()

  expect(work).toHaveTextContent(pt.library.noAuthor)
  expect(work).toHaveTextContent('txt· 2024')
})

test('opening a document from the home shows it in the reader', async () => {
  const { calls, user } = await renderApp(withLibrary)
  await user.click(await libraryWork())

  expect(await screen.findByText('Conteúdo do trabalho')).toBeInTheDocument()
  expect(calls).toContainEqual({ cmd: 'open_document', args: { id: 'd-v3' } })
})

test('the sidebar of the home lists the projects with their document count', async () => {
  await renderApp()

  expect(within(projects()).getByRole('button', { name: 'Faculdade' }).parentElement).toHaveTextContent('2')
})

test('a project of the sidebar opens there and the home stays', async () => {
  const { user } = await renderApp()
  await user.click(within(projects()).getByRole('button', { name: 'Faculdade' }))

  expect(within(projects()).getByRole('button', { name: 'Faculdade' })).toHaveAttribute('aria-expanded', 'true')
  expect(home().getByRole('heading', { name: pt.home.title, level: 1 })).toBeInTheDocument()
})

test('the logo goes back to the home', async () => {
  const { user } = await renderApp()
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByText('Conteúdo do trabalho')
  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))

  expect(home().getByRole('heading', { name: pt.home.title, level: 1 })).toBeInTheDocument()
})

test('an anchor link scrolls the page to its heading', async () => {
  const { user } = await renderApp()
  await openReferences(user)
  const heading = screen.getByRole('heading', { name: 'Notas' })
  heading.scrollIntoView = vi.fn()
  await user.click(screen.getByRole('link', { name: 'notas' }))

  await waitFor(() => expect(heading.scrollIntoView).toHaveBeenCalled())
})

test('an anchor to a missing heading does nothing', async () => {
  const { calls, user } = await renderApp()
  await openReferences(user)
  await user.click(screen.getByRole('link', { name: 'nada' }))

  await waitFor(() => expect(calls).toContainEqual({ cmd: 'follow_link', args: { id: 'd-ref', href: '#nada' } }))
  expect(screen.queryByText(pt.document.linkUnsupported)).not.toBeInTheDocument()
  expect(screen.getByRole('heading', { name: 'Referências', level: 1 })).toBeInTheDocument()
})

test('an empty workspace says so in projects and recents', async () => {
  await renderApp({ list_dir: () => ({ folders: [], documents: [] }), get_recent_documents: () => [] })

  expect(within(projects()).getByText(pt.sidebar.projectsEmpty)).toBeInTheDocument()
  expect(within(section(pt.sidebar.recents)).getByText(pt.sidebar.recentsEmpty)).toBeInTheDocument()
})

test('a workspace with documents shows no empty text', async () => {
  await renderApp()

  expect(screen.queryByText(pt.sidebar.projectsEmpty)).not.toBeInTheDocument()
  expect(screen.queryByText(pt.sidebar.recentsEmpty)).not.toBeInTheDocument()
})

test('an rtf document opens in the reader with the html the core made of it', async () => {
  const carta = { ...ROOT.documents[0], id: 'd-rtf', name: 'Carta.rtf', format: 'rtf' as const }
  const { calls, user } = await renderApp({
    list_dir: () => ({ ...ROOT, documents: [...ROOT.documents, carta] }),
    open_document: () => ({ document: carta, folders: [], derived: false, conversionTargets: [], position: null }),
    get_markdown_content: () => ({ html: '<h1 id="folio-h-carta">Carta</h1><p>Olá, <strong>mundo</strong></p>', truncated: false }),
  })

  await user.click(within(projects()).getByRole('button', { name: 'Carta.rtf' }))

  expect(await screen.findByRole('heading', { name: 'Carta', level: 1 })).toBeInTheDocument()
  expect(screen.getByText('mundo').tagName).toBe('STRONG')
  expect(calls).toContainEqual({ cmd: 'get_markdown_content', args: { id: 'd-rtf' } })
})

const CARTA_ODT = { ...ROOT.documents[0], id: 'd-odt', name: 'Carta.odt', format: 'odt' as const }
const odtCommands = (position: unknown = null, bytes = () => new ArrayBuffer(8)) => ({
  list_dir: () => ({ ...ROOT, documents: [...ROOT.documents, CARTA_ODT] }),
  open_document: (args: unknown) => {
    const odt = (args as { id: string }).id === CARTA_ODT.id
    return { document: odt ? CARTA_ODT : ROOT.documents[0], folders: [], derived: false, conversionTargets: [], position: odt ? position : null }
  },
  get_document_bytes: bytes,
})

test('an odt document opens in the reader with the pdf the core composed of it', async () => {
  vi.mocked(openPdf).mockClear()
  const { calls, user } = await renderApp(odtCommands())

  await user.click(within(projects()).getByRole('button', { name: 'Carta.odt' }))

  await waitFor(() => expect(openPdf).toHaveBeenCalled())
  expect(calls).toContainEqual({ cmd: 'get_document_bytes', args: { id: 'd-odt', password: null } })
  expect(calls.map(({ cmd }) => cmd)).not.toContain('get_markdown_content')
})

test('an empty odt opens in the reader as an empty document, without the pdf viewer', async () => {
  vi.mocked(openPdf).mockClear()
  const { user } = await renderApp(odtCommands(null, () => new ArrayBuffer(0)))

  await user.click(within(projects()).getByRole('button', { name: 'Carta.odt' }))

  expect(await screen.findByText(pt.document.stage.empty)).toBeInTheDocument()
  expect(openPdf).not.toHaveBeenCalled()
})

test('an odt saved with a scroll position first saves the page that fraction falls on', async () => {
  // The engine reports four pages, opening on the page the start resolves to.
  vi.mocked(openPdf).mockImplementationOnce((_container, _bytes, start, events) => {
    const current = resolvePageStart(start.page, 4) ?? 1
    setTimeout(() => events.onPages({ current, total: 4 }))
    return { turn: vi.fn(), goTo: vi.fn(), setZoom: vi.fn(), setWholePage: vi.fn(), close: vi.fn() }
  })
  const { calls, user } = await renderApp(odtCommands({ kind: 'Scroll', fraction: 0.5 }))
  await user.click(within(projects()).getByRole('button', { name: 'Carta.odt' }))
  await waitFor(() => expect(openPdf).toHaveBeenCalled())
  await user.click(within(projects()).getByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByRole('article')

  const saved = calls.filter(({ cmd }) => cmd === 'save_position').map(({ args }) => (args as { position: unknown }).position)
  expect(saved[0]).toEqual({ kind: 'Page', page: 3 })
  expect(saved).not.toContainEqual(expect.objectContaining({ kind: 'Scroll' }))
})
