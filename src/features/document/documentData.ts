import type { DisplayText } from '@/lib/bindings/DisplayText'
import type { DocumentView } from '@/lib/bindings/DocumentView'
import type { EpubBook } from '@/lib/bindings/EpubBook'
import type { MarkdownContent } from '@/lib/bindings/MarkdownContent'
import { isBridgeError } from '@/lib/i18n/errors'
import { closeEpub, openEpub } from '@/features/epub/api'
import { closeTable, openTable } from '@/features/table/api'
import type { TableInfo } from '@/lib/bindings/TableInfo'
import { getDocumentBytes, getMarkdownContent, getTextContent } from './api'
import type { DocumentFormat, OpenDocument, StageContent } from './types'

export function toOpenDocument({ document, folders, derived, conversionTargets, position, width, height }: DocumentView): OpenDocument {
  const { id, name, format, valid } = document
  return { id, name, format, folders, derived, conversions: conversionTargets, valid, protected: document.protected, position, width, height }
}

// Which stage state a failed load shows (specs/07-reader.md, "Estados do palco").
export function failedContent(error: unknown): StageContent {
  if (!isBridgeError(error)) return { status: 'failed' }
  if (error.kind === 'DocumentNotFound' || error.kind === 'InboxDocumentNotFound') return { status: 'notFound' }
  if (error.kind === 'InvalidDocument') return { status: 'invalid' }
  if (error.kind === 'TooLarge') return { status: 'tooLarge', limit: error.limit }
  if (error.kind === 'ImageTooLarge') return { status: 'imageTooLarge', maxMegapixels: error.maxMegapixels }
  if (error.kind === 'SheetTooLarge') return { status: 'sheetTooLarge', maxCells: error.maxCells }
  if (error.kind === 'DrmProtected') return { status: 'drm' }
  if (error.kind === 'UnsupportedProtection') return { status: 'unsupportedProtection' }
  if (error.kind === 'PasswordRequired') return { status: 'password', wrong: false }
  if (error.kind === 'WrongPassword') return { status: 'password', wrong: true }
  return { status: 'failed' }
}

/** Where the stage content of a document comes from. */
export type ContentSource = {
  text: () => Promise<DisplayText>
  markdown: () => Promise<MarkdownContent>
  bytes: (password: string | null) => Promise<ArrayBuffer>
  /** Only the workspace has tables: the inbox shows no CSV. */
  table?: (password: string | null) => Promise<{ id: string; info: TableInfo }>
  /** Only the workspace has books: the inbox does not read EPUB yet. */
  epub?: () => Promise<{ id: string; book: EpubBook }>
}

// A document of the workspace, by id.
export const workspaceSource = (id: string): ContentSource => ({
  text: () => getTextContent(id),
  markdown: () => getMarkdownContent(id),
  bytes: (password) => getDocumentBytes(id, password),
  table: async (password) => ({ id, info: await openTable(id, { password }) }),
  epub: async () => ({ id, book: await openEpub(id) }),
})

// Formats the core turns into HTML for the stage (an ODT is paged: see odtContent).
const HTML_FORMATS: ReadonlySet<DocumentFormat> = new Set(['md', 'rtf'])

// The stage content for an opened document, by format. `password` opens a
// protected DOCX; pdf.js asks for a PDF's itself. The core turns an RTF into
// the same HTML as the MD (specs/15-rtf.md) and an ODT into a PDF composed in
// memory, shown by the PDF viewer (specs/16-odt.md); a protected ODT is not
// read at all (the core cannot decrypt it).
export async function loadContent(
  document: Pick<OpenDocument, 'format' | 'valid' | 'width' | 'height'> & Partial<Pick<OpenDocument, 'protected'>>,
  source: ContentSource,
  password: string | null = null,
): Promise<StageContent> {
  if (!document.valid) return { status: 'invalid' }
  if (document.format === 'odt' && document.protected) return { status: 'unsupportedProtection' }
  if (document.format === 'epub') return epubContent(source)
  if (isTable(document.format)) return tableContent(source, password)
  try {
    if (document.format === 'txt') return { status: 'text', ...(await source.text()) }
    if (HTML_FORMATS.has(document.format)) return { status: 'html', ...(await source.markdown()) }
    if (document.format === 'jpeg' || document.format === 'png') return imageContent(document, await source.bytes(null))
    if (document.format === 'odt') return odtContent(await source.bytes(null))
    if (document.format === 'pdf') return { status: 'pdf', bytes: await source.bytes(null) }
    return { status: 'docx', bytes: await source.bytes(password) }
  } catch (error) {
    return failedContent(error)
  }
}

// Releases the core session `loadContent` opened, for content no display will show.
export function releaseContent(content: StageContent): void {
  if (content.status === 'epub') closeEpub(content.id).catch(console.error)
  if (content.status === 'table') closeTable(content.id).catch(console.error)
}

// An ODT with no content composes an empty PDF, which pdf.js cannot open.
const odtContent = (bytes: ArrayBuffer): StageContent => (bytes.byteLength === 0 ? { status: 'empty' } : { status: 'pdf', bytes })

const isTable = (format: DocumentFormat) => format === 'csv' || format === 'xlsx' || format === 'ods'

// A table opens in the core, with the password of a protected XLSX; a source without tables (the inbox) cannot show one.
async function tableContent({ table }: ContentSource, password: string | null): Promise<StageContent> {
  if (!table) return { status: 'notDisplayable' }
  try {
    return { status: 'table', ...(await table(password)) }
  } catch (error) {
    return failedContent(error)
  }
}

// A book opens in the core; a source without books (the inbox) cannot show one.
async function epubContent({ epub }: ContentSource): Promise<StageContent> {
  if (!epub) return { status: 'notDisplayable' }
  try {
    return { status: 'epub', ...(await epub()) }
  } catch (error) {
    return failedContent(error)
  }
}

/** The pixels of an image stage content, when the core read them. */
export function imageSize({ width, height }: { width: number | null; height: number | null }): { width: number; height: number } | null {
  return width === null || height === null ? null : { width, height }
}

function imageContent({ width, height }: Pick<OpenDocument, 'width' | 'height'>, bytes: ArrayBuffer): StageContent {
  return { status: 'image', bytes, width: width ?? null, height: height ?? null }
}

/** The name split before its extension, which renaming keeps (specs/04-documentos.md, "Operações"). */
export function splitExtension(name: string): { stem: string; extension: string } {
  const at = name.lastIndexOf('.')
  return at > 0 ? { stem: name.slice(0, at), extension: name.slice(at) } : { stem: name, extension: '' }
}
