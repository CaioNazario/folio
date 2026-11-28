import type { InboxDocument } from '@/lib/bindings/InboxDocument'
import type { InboxItem, InboxListing } from './types'

// Names are raw bytes: keyed as given, never decoded here.
export const fileKey = (fileName: number[]) => `inbox:${fileName.join(',')}`

export function toInboxItem(document: InboxDocument): InboxItem {
  const { fileName, name, format, valid, size, modifiedAt } = document
  return { key: fileKey(fileName), fileName, name, format, valid, size, modifiedAt: new Date(modifiedAt) }
}

/** The count beside "Entrada" in the sidebar, once listed. */
export function inboxCount(listing: InboxListing): number | null {
  return listing.status === 'ready' ? listing.items.length : null
}
