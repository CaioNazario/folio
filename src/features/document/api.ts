import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import type { DisplayText } from '@/lib/bindings/DisplayText'
import type { Document } from '@/lib/bindings/Document'
import type { DocumentProperties } from '@/lib/bindings/DocumentProperties'
import type { DocumentView } from '@/lib/bindings/DocumentView'
import type { ExternalLinkPrompt } from '@/lib/bindings/ExternalLinkPrompt'
import type { LinkTarget } from '@/lib/bindings/LinkTarget'
import type { MarkdownContent } from '@/lib/bindings/MarkdownContent'
import type { ReadingPosition } from '@/lib/bindings/ReadingPosition'
import type { RelativePath } from '@/lib/bindings/RelativePath'

export function openDocument(id: string): Promise<DocumentView> {
  return invoke<DocumentView>('open_document', { id })
}

// Renames keeping the extension (specs/04-documentos.md, "Operações").
export function renameDocument(id: string, newStem: string): Promise<Document> {
  return invoke<Document>('rename_document', { id, newStem })
}

// The core finds the file; the path never reaches the UI (specs/10-compartilhamento.md).
export function showDocumentInFolder(id: string): Promise<void> {
  return invoke('show_document_in_folder', { id })
}

// The file goes on the clipboard, served by the app while it runs.
export function copyDocumentFile(id: string): Promise<void> {
  return invoke('copy_document_file', { id })
}

// Into a project or folder (null: the workspace root), with a suffix when
// the name is taken there; null when it was already there.
export function moveDocument(id: string, parent: RelativePath | null): Promise<Document | null> {
  return invoke<Document | null>('move_document', { id, parent })
}

// The system drag of the file, once the drag leaves the window.
export function dragDocumentOut(id: string): Promise<void> {
  return invoke('drag_document_out', { id })
}

export function trashDocument(id: string): Promise<void> {
  return invoke('trash_document', { id })
}

export function getTextContent(id: string): Promise<DisplayText> {
  return invoke<DisplayText>('get_text_content', { id })
}

// Raw bytes over the bridge (specs/07-reader.md, "Exibição"). `password`
// opens a protected DOCX; pdf.js asks for a PDF's itself.
export function getDocumentBytes(id: string, password: string | null = null): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>('get_document_bytes', { id, password })
}

export function getMarkdownContent(id: string): Promise<MarkdownContent> {
  return invoke<MarkdownContent>('get_markdown_content', { id })
}

// Called once the stage actually shows the document (specs/06). Must come
// before savePosition: the position lives in the recents row.
export function recordOpened(id: string): Promise<void> {
  return invoke('record_opened', { id })
}

export function savePosition(id: string, position: ReadingPosition): Promise<void> {
  return invoke('save_position', { id, position })
}

// The backend resolves the link and opens nothing: an External one comes
// back, and the UI hands it to openExternalLink.
export function followLink(id: string, href: string): Promise<LinkTarget> {
  return invoke<LinkTarget>('follow_link', { id, href })
}

// Asks the user in a native dialog and, if confirmed, opens the link in the
// system browser or mail app; the backend resolves it again and only an
// External target is asked about. `prompt` carries the words in the active
// language; the backend adds the host and the address.
export function openExternalLink(id: string, href: string, prompt: ExternalLinkPrompt): Promise<void> {
  return invoke<void>('open_external_link', { id, href, prompt })
}

// Everything the Properties dialog shows, in one command (specs/07-reader.md).
export function getProperties(id: string): Promise<DocumentProperties> {
  return invoke<DocumentProperties>('get_properties', { id })
}

// The window itself (Design/specs/14-fullscreen.md, "Sistema").
export function setWindowFullscreen(on: boolean): Promise<void> {
  return getCurrentWindow().setFullscreen(on)
}

export function isWindowFullscreen(): Promise<boolean> {
  return getCurrentWindow().isFullscreen()
}

export function onWindowResized(handler: () => void): Promise<() => void> {
  return getCurrentWindow().onResized(handler)
}

type ImmersiveBridge = { setImmersive: (on: boolean) => void }

// Android has no window to put in fullscreen: the activity hides the system
// bars through the FolioAndroid bridge instead.
export async function setImmersive(on: boolean): Promise<void> {
  const bridge = (window as { FolioAndroid?: Partial<ImmersiveBridge> }).FolioAndroid
  bridge?.setImmersive?.(on)
}
