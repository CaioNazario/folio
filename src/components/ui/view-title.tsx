import type { ReactNode } from 'react'
import { SidebarButton } from './sidebar-button'

// The title of a full-page view, after the button that shows the sidebar.
export function ViewTitle({ children }: { children: ReactNode }) {
  return (
    <div className="flex min-w-0 flex-1 items-center gap-2.5">
      <SidebarButton />
      <h1 className="m-0 text-display font-semibold tracking-[-0.01em] text-tx-1">{children}</h1>
    </div>
  )
}
