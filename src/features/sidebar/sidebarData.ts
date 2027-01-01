import type { DirContents } from '@/lib/bindings/DirContents'
import type { Favorite } from '@/lib/bindings/Favorite'
import type { RecentDocument } from '@/lib/bindings/RecentDocument'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import type { ShownFolder } from '@/lib/bindings/ShownFolder'
import type { WorkspaceSummary as SummaryBinding } from '@/lib/bindings/WorkspaceSummary'
import type { FavoriteItem, PinTarget, RecentItem, TreeLevel, WorkspaceSummary } from './types'

// Paths are raw bytes: compared and keyed as given, never built here. They
// are only cut at `/` (byte 47), which no component contains, to find the
// folders above one.
export const pathKey = (path: RelativePath) => `dir:${path.join(',')}`

const SLASH = 47

export const samePath = (a: RelativePath, b: RelativePath) => a.length === b.length && a.every((byte, at) => byte === b[at])

const utf8 = new TextDecoder()

/** Where the document at `path` is, by folder names for the UI ("Faculdade/TCC");
 * empty at the root. Invalid UTF-8 shows as U+FFFD, like every name. */
export function locationOf(path: RelativePath): string {
  const parent = parentPaths(path).at(-1)
  return parent ? utf8.decode(new Uint8Array(parent)) : ''
}

/** The folders above `path`, outermost first. */
export const parentPaths = (path: RelativePath): RelativePath[] =>
  path.flatMap((byte, at) => (byte === SLASH ? [path.slice(0, at)] : []))

export const pinKey = (target: PinTarget) => (target.kind === 'document' ? `doc:${target.id}` : pathKey(target.path))

export function toTreeLevel(contents: DirContents): TreeLevel {
  return {
    folders: contents.folders.map((entry) => ({
      key: pathKey(entry.path),
      path: entry.path,
      name: entry.name,
      count: entry.documentCount,
      otherWorkspace: entry.kind === 'OtherWorkspace',
      icon: entry.icon,
    })),
    documents: contents.documents.map(({ id, name, valid }) => ({ id, name, valid })),
  }
}

export function toFavoriteItem({ name, target, format }: Favorite): FavoriteItem {
  const pin: PinTarget = target.kind === 'Document' ? { kind: 'document', id: target.id } : { kind: 'folder', path: target.path }
  return { key: pinKey(pin), name, target: pin, format: format ?? null }
}

export function toRecentItem(recent: RecentDocument): RecentItem {
  const { id, name, project, format, size, openedAt } = recent
  return { id, name, project, format, size, openedAt: new Date(openedAt) }
}

export function toWorkspaceSummary({ location, userName, totals }: SummaryBinding): WorkspaceSummary {
  return { path: location, userName, fileCount: totals.documents, totalBytes: totals.size }
}

// What the tree shows in a folder, for the core to compare with the disk; a
// level not listed yet has nothing to compare.
export function toShownFolder(dir: RelativePath | null, level: TreeLevel | null | undefined): ShownFolder {
  const folders = level?.folders.map(({ path, otherWorkspace }) => ({ path, otherWorkspace }))
  const documents = level?.documents.map(({ id }) => id)
  return { dir, folders: folders ?? null, documents: documents ?? null }
}
