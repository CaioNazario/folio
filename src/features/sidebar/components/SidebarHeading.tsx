import type { ReactNode } from 'react'
import { SectionLabel } from '@/components/ui/section-label'

// Title of a sidebar section (Design/specs/06-components.md, "Rótulo de seção").
export function SidebarHeading({ id, children }: { id: string; children: ReactNode }) {
  return (
    <SectionLabel id={id} tone="sidebar" className="mx-[10px] mt-[18px] mb-1.5 leading-[18.2px]">
      {children}
    </SectionLabel>
  )
}
