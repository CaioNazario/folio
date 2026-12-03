import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { ScanProgress } from '@/lib/bindings/ScanProgress'
import { guardPicker } from '@/lib/pickerError'

// Opens the last workspace; false on first run (no workspace yet).
export function openLastWorkspace(): Promise<boolean> {
  return invoke<boolean>('open_last_workspace')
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
