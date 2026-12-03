import type { Format } from '@/lib/bindings/Format'
import type { TrashItem } from '@/lib/bindings/TrashItem'

const FORMATS: readonly string[] = ['pdf', 'docx', 'md', 'txt']
const DAY_MS = 24 * 60 * 60 * 1000

/** The format a trashed document's name says; null for a folder or an odd name. */
export function formatOfName(name: string): Format | null {
  const extension = name.slice(name.lastIndexOf('.') + 1).toLowerCase()
  return name.includes('.') && FORMATS.includes(extension) ? (extension as Format) : null
}

/** Days until the item is deleted for good, at least 1 (specs/11-lixeira.md). */
export function daysLeft(item: TrashItem, now: Date): number {
  return Math.max(1, Math.ceil((item.purgeAt - now.getTime()) / DAY_MS))
}

/** Where the item was: its folder, the root, or the inbox. */
export type Origin = { kind: 'inbox' } | { kind: 'root' } | { kind: 'folder'; path: string }

export function originOf(item: TrashItem): Origin {
  if (item.origin === 'inbox' || item.originalPath === null) return { kind: item.origin === 'inbox' ? 'inbox' : 'root' }
  const slash = item.originalPath.lastIndexOf('/')
  return slash < 0 ? { kind: 'root' } : { kind: 'folder', path: item.originalPath.slice(0, slash) }
}
