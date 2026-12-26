import { FontSelector } from '@/features/preferences/components/FontSelector'
import { LanguageSelector } from '@/features/preferences/components/LanguageSelector'
import { ThemeSelector } from '@/features/preferences/components/ThemeSelector'
import type { WorkspaceSummary } from '../types'
import { WorkspaceLine } from './WorkspaceLine'

// Footer (Design/specs/03-sidebar.md, 3.4): the workspace on the first line
// and the preference buttons, of equal width, on the second.
export function SidebarFooter({ workspace }: { workspace: WorkspaceSummary | null }) {
  return (
    <footer className="shrink-0">
      {workspace && <WorkspaceLine workspace={workspace} />}
      <div className="flex gap-1 px-[10px] pb-[10px]">
        <FontSelector />
        <LanguageSelector />
        <ThemeSelector />
      </div>
    </footer>
  )
}
