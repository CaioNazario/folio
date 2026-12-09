import type { ContentSource } from '@/features/document/documentData'
import type { DirEntry } from '@/lib/bindings/DirEntry'
import type { InboxDocument } from '@/lib/bindings/InboxDocument'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import { getInboxDocumentBytes, getInboxMarkdownContent, getInboxTextContent } from './api'
import type { Destination, InboxItem, InboxListing } from './types'

// Names are raw bytes: keyed as given, never decoded here.
export const fileKey = (fileName: number[]) => `inbox:${fileName.join(',')}`

export function toInboxItem(document: InboxDocument): InboxItem {
  const { fileName, name, format, valid, size, modifiedAt } = document
  const item = { key: fileKey(fileName), fileName, name, format, valid, size, modifiedAt: new Date(modifiedAt) }
  return { ...item, protected: document.protected }
}

/** The count beside "Entrada" in the sidebar, once listed. */
export function inboxCount(listing: InboxListing): number | null {
  return listing.status === 'ready' ? listing.items.length : null
}

// The Reader's content of a file of the inbox, read straight from its folder.
export const inboxSource = (fileName: number[]): ContentSource => ({
  text: () => getInboxTextContent(fileName),
  markdown: () => getInboxMarkdownContent(fileName),
  bytes: (password) => getInboxDocumentBytes(fileName, password),
})

const SLASH = 47
const destinationKey = (path: RelativePath) => `dest:${path.join(',')}`

// The destinations come parents first, so each label extends the trail of
// names above it: "Faculdade/TCC".
export function toDestinations(entries: DirEntry[]): Destination[] {
  const trail: string[] = []
  return entries.map(({ path, name }) => {
    trail.length = path.filter((byte) => byte === SLASH).length
    trail.push(name)
    return { key: destinationKey(path), path, label: trail.join('/') }
  })
}

/** The last destination, when it is still one of them. */
export function findDestination(destinations: Destination[], path: RelativePath | null): Destination | null {
  if (!path) return null
  return destinations.find((destination) => destination.key === destinationKey(path)) ?? null
}
