import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeAll, beforeEach, expect, test, vi } from 'vitest'
import { openPdf } from '@/features/document/pdf/pdfEngine'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { ROOT, workspaceCommands } from './fixtures'

// pdf.js does not run in jsdom.
vi.mock('@/features/document/pdf/pdfEngine', () => ({ openPdf: vi.fn() }))

// Loading the lazy chunk up front keeps its cost out of the findBy timeouts.
beforeAll(async () => {
  await import('@/features/document/components/PdfDisplay')
})

/** Byte length of each buffer as the engine received it. */
let received: number[] = []

// Like pdf.js: reads the buffer, which throws when it is detached, and then
// transfers it to the worker.
beforeEach(() => {
  received = []
  vi.mocked(openPdf).mockImplementation((_container, bytes) => {
    received.push(new Uint8Array(bytes).byteLength)
    structuredClone(bytes, { transfer: [bytes] })
    return { turn: vi.fn(), goTo: vi.fn(), setZoom: vi.fn(), setWholePage: vi.fn(), close: vi.fn() }
  })
  // The development build copies the bytes, which hides the transfer.
  vi.stubEnv('DEV', false)
})

afterEach(() => {
  vi.unstubAllEnvs()
})

const file = (id: string, name: string, format: 'pdf' | 'odt' | 'txt') => ({ ...ROOT.documents[0], id, name, format })
const PDF = file('d-pdf', 'Artigo.pdf', 'pdf')
const ODT = file('d-odt', 'Carta.odt', 'odt')
const TEXT = file('d-readme', 'Leia-me.txt', 'txt')

async function renderApp(overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(
    workspaceCommands({
      list_dir: () => ({ folders: [], documents: [PDF, ODT, TEXT] }),
      open_document: (args) => {
        const document = [PDF, ODT, TEXT].find((item) => item.id === (args as { id: string }).id)
        return { document, folders: [], derived: false, conversionTargets: [], position: null }
      },
      ...overrides,
    }),
  )
  render(<App preferences={DEFAULT_PREFERENCES} />)
  await screen.findByText('1.284 arquivos · 3,2 GB')
  return { calls, user: userEvent.setup() }
}

const sidebar = () => within(screen.getByRole('complementary', { name: pt.shell.sidebar }))
const fileButton = (name: string) => within(sidebar().getByRole('region', { name: pt.sidebar.projects })).getByRole('button', { name })

async function reopenFromHome(name: string) {
  const { user } = await renderApp()
  await user.click(fileButton(name))
  await waitFor(() => expect(received).toHaveLength(1))
  await user.click(screen.getByRole('button', { name: pt.sidebar.home }))
  await user.click(fileButton(name))
  await waitFor(() => expect(received).toHaveLength(2))
}

function expectShown(name: string) {
  expect(received).toEqual([8, 8])
  expect(screen.getByRole('heading', { name })).toBeInTheDocument()
  expect(screen.getByRole('complementary', { name: pt.shell.sidebar })).toBeInTheDocument()
}

test('reopens the same pdf from the home with freshly read bytes', async () => {
  await reopenFromHome('Artigo.pdf')

  expectShown('Artigo.pdf')
})

test('reopens the same odt from the home with freshly read bytes', async () => {
  await reopenFromHome('Carta.odt')

  expectShown('Carta.odt')
})

test('returns to a pdf left for another document that was still loading', async () => {
  const { calls, user } = await renderApp({ get_text_content: () => new Promise(() => {}) })
  await user.click(fileButton('Artigo.pdf'))
  await waitFor(() => expect(received).toHaveLength(1))
  await user.click(fileButton('Leia-me.txt'))
  await waitFor(() => expect(calls).toContainEqual({ cmd: 'get_text_content', args: { id: 'd-readme' } }))
  await user.click(fileButton('Artigo.pdf'))
  await waitFor(() => expect(received).toHaveLength(2))

  expectShown('Artigo.pdf')
})
