import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, test, vi } from 'vitest'
import { DEFAULT_PREFERENCES } from '@/features/preferences/api'
import type { Document } from '@/lib/bindings/Document'
import type { InboxDocument } from '@/lib/bindings/InboxDocument'
import type { Metadata } from '@/lib/bindings/Metadata'
import { openPdf } from '@/features/document/pdf/pdfEngine'
import { pt } from '@/lib/i18n/pt'
import { mockCommands } from '@/test-utils'
import { App } from './App'
import { workspaceCommands } from './fixtures'

// pdf.js does not run in jsdom.
vi.mock('@/features/document/pdf/pdfEngine', () => ({
  openPdf: vi.fn(() => ({ turn: vi.fn(), setZoom: vi.fn(), setWholePage: vi.fn(), close: vi.fn() })),
}))

// Acceptance of the formats of stage B in the shell (specs 04, 09, 12, 14 and
// 15; Design 05, 09, 15 and 17): the inbox preview and the Properties dialog.

const main = () => within(screen.getByRole('main'))
const inboxItem = (name: string, format: InboxDocument['format']): InboxDocument =>
  ({ fileName: [...name].map((c) => c.charCodeAt(0)), name, format, valid: true, protected: false, size: 1024, modifiedAt: Date.now() - 60_000 })

async function openInboxWith(item: InboxDocument, overrides: Parameters<typeof workspaceCommands>[0] = {}) {
  const calls = mockCommands(workspaceCommands({ list_inbox: () => [item], show_inbox_document_in_folder: () => null, ...overrides }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const user = userEvent.setup()
  await screen.findByText('1.284 arquivos · 3,2 GB')
  const sidebar = within(screen.getByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(sidebar.getByRole('button', { name: new RegExp(pt.inbox.title) }))
  await main().findByRole('heading', { name: pt.inbox.title })
  await user.click(await main().findByRole('button', { name: new RegExp(item.name.replace('.', '\\.')) }))
  return { calls }
}

test.each([
  ['Notas.xlsx', 'xlsx'],
  ['Notas.ods', 'ods'],
  ['Livro.epub', 'epub'],
] as const)('the inbox does not display %s yet and offers to show it in the folder', async (name, format) => {
  const { calls } = await openInboxWith(inboxItem(name, format))

  expect(await screen.findByText(pt.document.stage.notDisplayable)).toBeInTheDocument()
  expect(screen.getAllByRole('button', { name: pt.document.showInFolder }).length).toBeGreaterThan(0)
  expect(calls.map(({ cmd }) => cmd)).not.toContain('record_opened')
})

test('the inbox previews an rtf with the html the core made of it', async () => {
  const markdown = { html: '<h1>Carta</h1><p>Olá <strong>mundo</strong></p>', truncated: false }
  const { calls } = await openInboxWith(inboxItem('Carta.rtf', 'rtf'), { get_inbox_markdown_content: () => markdown })

  expect(await screen.findByRole('heading', { name: 'Carta', level: 1 })).toBeInTheDocument()
  expect(screen.getByText('mundo').tagName).toBe('STRONG')
  expect(calls.map(({ cmd }) => cmd)).toContain('get_inbox_markdown_content')
})

test('the inbox previews an odt with the pdf the core composed of it', async () => {
  const { calls } = await openInboxWith(inboxItem('Carta.odt', 'odt'), { get_inbox_document_bytes: () => new ArrayBuffer(8) })

  await waitFor(() => expect(openPdf).toHaveBeenCalled())
  expect(calls.map(({ cmd }) => cmd)).toContain('get_inbox_document_bytes')
  expect(calls.map(({ cmd }) => cmd)).not.toContain('get_inbox_markdown_content')
})

test('a protected odt in the inbox says it is protected without reading it', async () => {
  const { calls } = await openInboxWith({ ...inboxItem('Cofre.odt', 'odt'), protected: true })

  expect(await screen.findByText(pt.errors.UnsupportedProtection)).toBeInTheDocument()
  expect(calls.map(({ cmd }) => cmd)).not.toContain('get_inbox_markdown_content')
})

const TXT: Document = { id: 'd-readme', path: [1], name: 'Leia-me.txt', format: 'txt', valid: true, protected: false, size: 42, modifiedAt: 0, createdAt: null }
const EMPTY: Metadata = { title: null, author: null, subject: null, keywords: [], createdAt: null, modifiedAt: null, pages: null, extra: {} }

async function propertiesOf(format: Document['format'], metadata: Metadata) {
  const document = { ...TXT, format }
  mockCommands(workspaceCommands({ get_properties: () => ({ document, location: [], metadata, convertedFrom: null, derivatives: [] }) }))
  render(<App preferences={DEFAULT_PREFERENCES} />)
  const user = userEvent.setup()
  const sidebar = within(await screen.findByRole('complementary', { name: pt.shell.sidebar }))
  await user.click(await sidebar.findByRole('button', { name: 'Leia-me.txt' }))
  await screen.findByText('Conteúdo do trabalho')
  await user.click(screen.getByRole('button', { name: pt.document.more }))
  await user.click(screen.getByRole('menuitem', { name: pt.document.properties }))
  return within(await screen.findByRole('dialog', { name: pt.document.properties }))
}

const rowValue = (dialog: ReturnType<typeof within>, label: string) => dialog.getByText(label).nextElementSibling?.textContent

test('properties of a spreadsheet list its sheets and author', async () => {
  const dialog = await propertiesOf('xlsx', { ...EMPTY, author: 'Ana', extra: { sheets: 3, creator: 'LibreOffice' } })

  expect(rowValue(dialog, pt.document.propertiesDialog.author)).toBe('Ana')
  expect(rowValue(dialog, pt.document.propertiesDialog.extra.sheets)).toBe('3')
})

test('properties of an epub use translated labels for publisher, language, description, chapters and layout', async () => {
  const extra = { publisher: 'Garnier', language: 'pt-BR', description: 'Um clássico.', chapters: 12, layout: 'fixed' }
  const dialog = await propertiesOf('epub', { ...EMPTY, title: 'Dom Casmurro', author: 'Machado', extra })

  expect(rowValue(dialog, 'Editora')).toBe('Garnier')
  expect(rowValue(dialog, 'Idioma')).toBe('pt-BR')
  expect(rowValue(dialog, 'Descrição')).toBe('Um clássico.')
  expect(rowValue(dialog, 'Capítulos')).toBe('12')
  expect(rowValue(dialog, 'Layout')).toBe('Layout fixo')
})

test('properties of an rtf show title, author and comments', async () => {
  const dialog = await propertiesOf('rtf', { ...EMPTY, title: 'Carta', author: 'Ana', extra: { comments: 'Rascunho' } })

  expect(rowValue(dialog, pt.document.propertiesDialog.title)).toBe('Carta')
  expect(rowValue(dialog, pt.document.propertiesDialog.extra.comments)).toBe('Rascunho')
})
