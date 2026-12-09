import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { MigrationOutcome } from '@/lib/bindings/MigrationOutcome'
import type { ScanProgress } from '@/lib/bindings/ScanProgress'
import type { StorageAccess } from '@/lib/bindings/StorageAccess'
import { guardPicker } from '@/lib/pickerError'

// Opens the last workspace; false on first run (no workspace yet).
export function openLastWorkspace(): Promise<boolean> {
  return invoke<boolean>('open_last_workspace')
}

// "All files access" on Android 11+; Unsupported elsewhere
// (specs/03-workspace.md, "Workspace no Android").
export function getStorageAccess(): Promise<StorageAccess> {
  return invoke<StorageAccess>('get_storage_access')
}

// Opens the system screen; resolves with the state when the user comes back.
export function requestStorageAccess(): Promise<StorageAccess> {
  return invoke<StorageAccess>('request_storage_access')
}

export function migrateToPublicWorkspace(): Promise<MigrationOutcome> {
  return invoke<MigrationOutcome>('migrate_to_public_workspace')
}

export function getDefaultWorkspaceDir(): Promise<string> {
  return invoke<string>('get_default_workspace_dir')
}

// `defaultProject` names, in the active language, the project a new empty
// workspace starts with (specs/03-workspace.md, "Primeira execução").
export function createWorkspace(path: string, defaultProject: string): Promise<void> {
  return invoke('create_workspace', { path, defaultProject })
}

export function openWorkspace(path: string): Promise<void> {
  return invoke('open_workspace', { path })
}

// System folder picker, opened by the backend: only a folder picked there
// can be opened as a workspace (specs/03-workspace.md). The path comes back
// to be shown; null when cancelled.
export function pickWorkspaceDir(defaultPath: string): Promise<string | null> {
  return guardPicker(() => invoke<string | null>('pick_workspace_dir', { defaultPath }))
}

export function onScanProgress(handler: (progress: ScanProgress) => void): Promise<UnlistenFn> {
  return listen<ScanProgress>('scan-progress', (event) => handler(event.payload))
}

export function onScanFinished(handler: () => void): Promise<UnlistenFn> {
  return listen('scan-finished', () => handler())
}
