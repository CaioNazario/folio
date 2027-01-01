import type { Format } from '@/lib/bindings/Format'
import type { RelativePath } from '@/lib/bindings/RelativePath'

// View models the sidebar renders, mapped from the ts-rs bindings in
// sidebarData.ts. Directories have no stable id: they are keyed by path
// (specs/03-workspace.md, "Ícones").

export type DocumentRef = { id: string; name: string }

export type FolderRef = { path: RelativePath; name: string }

export type PinTarget = { kind: 'document'; id: string } | { kind: 'folder'; path: RelativePath }

/** `format` picks a document's icon; null for folders. */
export type FavoriteItem = { key: string; name: string; target: PinTarget; format: Format | null }

/** `icon` is the Lucide name chosen for it, null for the default folder. */
export type TreeFolder = FolderRef & { key: string; count: number; otherWorkspace: boolean; icon: string | null }

export type TreeDocument = DocumentRef & { valid: boolean }

export type TreeLevel = { folders: TreeFolder[]; documents: TreeDocument[] }

/** `project` is null at the workspace root. */
export type RecentItem = DocumentRef & { project: string | null; format: Format; size: number; openedAt: Date }

export type WorkspaceSummary = { path: string; userName: string; fileCount: number; totalBytes: number }

/** The inbox row; `count` is null until the first listing. */
export type SidebarInbox = { count: number | null; active: boolean }

/** The trash row; `count` is null until the first listing. */
export type SidebarTrash = { count: number | null; active: boolean }

export type SidebarData = {
  favorites: FavoriteItem[]
  recents: RecentItem[]
  /** False until the first answer: the empty text waits for it. */
  recentsLoaded: boolean
  workspace: WorkspaceSummary | null
}

export type TreeView = {
  root: TreeLevel
  /** False until the root is listed: the empty text waits for it. */
  loaded: boolean
  children: ReadonlyMap<string, TreeLevel>
  openKeys: ReadonlySet<string>
  toggle: (folder: FolderRef) => void
  /** Opens the folder if it is closed; a drag resting on it does this. */
  openFolder: (path: RelativePath) => void
}

/** The context menu of a document row (specs/10-compartilhamento.md). */
export type DocumentMenuActions = {
  onRename: (document: DocumentRef) => void
  onShowInFolder: (document: DocumentRef) => void
  onCopyFile: (document: DocumentRef) => void
  onProperties: (document: DocumentRef) => void
  onTrash: (document: DocumentRef) => void
}

/** The context menu of a project or folder row (specs/10-compartilhamento.md). */
export type FolderMenuActions = {
  onRename: (folder: FolderRef) => void
  onShowInFolder: (folder: FolderRef) => void
  onIcon: (folder: FolderRef, icon: string | null) => void
  onTrash: (folder: FolderRef) => void
}

export type SidebarActions = {
  /** The logo goes back to the Home. */
  onHome: () => void
  onImport: () => void
  onOpenInbox: () => void
  onOpenTrash: () => void
  onOpenDocument: (document: DocumentRef) => void
  onTogglePin: (target: PinTarget) => void
  documentMenu: DocumentMenuActions
  folderMenu: FolderMenuActions
  documentDrag: { onMove: (document: DocumentRef, folder: FolderRef) => void; onDragOut: (document: DocumentRef) => void }
}
