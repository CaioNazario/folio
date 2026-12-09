import { useCallback, useEffect, useState } from 'react'
import { getStorageAccess, migrateToPublicWorkspace, requestStorageAccess } from './api'

export type FileAccessState =
  | { status: 'checking' }
  | { status: 'asking'; refused: boolean }
  | { status: 'moving' }
  | { status: 'moveFailed' }
  | { status: 'done' }

// What the screen shows after the system answers; null when the workspace
// can move. Anything but Granted or Denied means the permission does not exist.
function answered(access: unknown, refused: boolean): FileAccessState | null {
  if (access === 'Granted') return null
  return access === 'Denied' ? { status: 'asking', refused } : { status: 'done' }
}

// Before any workspace opens on Android 11+ (specs/03-workspace.md,
// "Workspace no Android", "Ao iniciar"): without access, asks for it; with
// it, moves the private workspace to Documents/Folio. Elsewhere, done at once.
export function useFileAccess() {
  const [state, setState] = useState<FileAccessState>({ status: 'checking' })
  const migrate = useCallback(() => {
    setState({ status: 'moving' })
    migrateToPublicWorkspace()
      .then(() => setState({ status: 'done' }))
      .catch(() => setState({ status: 'moveFailed' }))
  }, [])
  const follow = useCallback((access: unknown, refused: boolean) => {
    const next = answered(access, refused)
    return next ? setState(next) : migrate()
  }, [migrate])
  useEffect(() => {
    getStorageAccess().then((access) => follow(access, false), () => setState({ status: 'done' }))
  }, [follow])
  const allow = () => requestStorageAccess().then((access) => follow(access, true), () => follow('Denied', true))
  return { state, allow, retry: migrate, notNow: () => setState({ status: 'done' }) }
}
