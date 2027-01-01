import { invoke } from '@tauri-apps/api/core'
import type { DirContents } from '@/lib/bindings/DirContents'
import type { Document } from '@/lib/bindings/Document'
import type { Favorite } from '@/lib/bindings/Favorite'
import type { Format } from '@/lib/bindings/Format'
import type { RecentDocument } from '@/lib/bindings/RecentDocument'
import type { RelativePath } from '@/lib/bindings/RelativePath'
import type { ShownFolder } from '@/lib/bindings/ShownFolder'
import type { WorkspaceSummary } from '@/lib/bindings/WorkspaceSummary'

export const RECENTS_LIMIT = 7
/** The whole list the core keeps (specs/06-busca-favoritos-recentes.md). */
export const ALL_RECENTS = 100

// What is directly inside `parent`; null is the workspace root.
export function listDir(parent: RelativePath | null): Promise<DirContents> {
  return invoke<DirContents>('list_dir', { parent })
}

// Catches the index up with the disk in the root and in `folders`; true when
// the tree is out of date (specs/05-indexacao.md, "Quando a indexação roda").
export function refreshFolders(folders: ShownFolder[]): Promise<boolean> {
  return invoke<boolean>('refresh_folders', { folders })
}

// Search by name (specs/06-busca-favoritos-recentes.md, "Busca").
export function searchDocuments(text: string, formats: Format[]): Promise<Document[]> {
  return invoke<Document[]>('search_documents', { text, formats })
}

export function getFavorites(): Promise<Favorite[]> {
  return invoke<Favorite[]>('get_favorites')
}

export function toggleFavoriteDocument(id: string): Promise<boolean> {
  return invoke<boolean>('toggle_favorite_document', { id })
}

export function toggleFavoriteDir(path: RelativePath): Promise<boolean> {
  return invoke<boolean>('toggle_favorite_dir', { path })
}

export function getRecentDocuments(limit = RECENTS_LIMIT): Promise<RecentDocument[]> {
  return invoke<RecentDocument[]>('get_recent_documents', { limit })
}

export function getWorkspaceSummary(): Promise<WorkspaceSummary> {
  return invoke<WorkspaceSummary>('get_workspace_summary')
}
