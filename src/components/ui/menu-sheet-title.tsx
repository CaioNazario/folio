import type { ReactNode } from 'react'

// The name of what a menu acts on, at the top of its bottom sheet in
// Android's drawer layout (Design/specs/12-android.md, "Menus em folha
// inferior"). The desktop dropdown has no title.
export function MenuSheetTitle({ children }: { children: ReactNode }) {
  return <div className="hidden shrink-0 truncate px-[14px] pt-2 pb-1.5 text-meta text-tx-8 drawer:block">{children}</div>
}
