import { ToastProvider } from '@/components/ui/toast'
import { PreferencesProvider } from '@/features/preferences/components/PreferencesProvider'
import { FileAccessGate } from '@/features/workspace/components/FileAccessGate'
import { WorkspaceGate } from '@/features/workspace/components/WorkspaceGate'
import type { Preferences } from '@/lib/bindings/Preferences'
import { Shell } from './Shell'
import { usePlatformMark } from './usePlatformMark'

// Providers, then file access (Android) and the workspace gate: the shell only shows with a workspace open.
export function App({ preferences }: { preferences: Preferences }) {
  usePlatformMark()
  return (
    <ToastProvider>
      <PreferencesProvider initial={preferences}>
        <FileAccessGate>
          <WorkspaceGate>
            <Shell />
          </WorkspaceGate>
        </FileAccessGate>
      </PreferencesProvider>
    </ToastProvider>
  )
}
