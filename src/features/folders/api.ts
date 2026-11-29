import { invoke } from '@tauri-apps/api/core'
import type { RelativePath } from '@/lib/bindings/RelativePath'

// Operations on projects and folders (specs/03-workspace.md, "Operações em
// projetos e pastas"); the core finds the directory from its path.
export function renameDir(path: RelativePath, newName: string): Promise<RelativePath> {
  return invoke<RelativePath>('rename_dir', { path, newName })
}

export function trashDir(path: RelativePath): Promise<void> {
  return invoke('trash_dir', { path })
}

// A Lucide name from the closed list, or null for the default folder.
export function setDirIcon(path: RelativePath, icon: string | null): Promise<void> {
  return invoke('set_dir_icon', { path, icon })
}

// Opens the directory in the file manager (specs/10-compartilhamento.md).
export function showDirInFolder(path: RelativePath): Promise<void> {
  return invoke('show_dir_in_folder', { path })
}
