import type * as React from 'react'
import { cn } from '@/lib/utils'

// The filter button of the Home and of the sidebar search
// (Design/specs/04-home.md, "Filtros"; Design/specs/03-sidebar.md, "Busca").
// 44px to touch (12-android.md).
const SHAPE =
  'inline-flex h-9 shrink-0 cursor-pointer items-center justify-center gap-[7px] rounded-9 border px-[13px] text-ui leading-[21px] whitespace-nowrap outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link drawer:min-h-11 android:min-h-11 [&_svg]:pointer-events-none [&_svg]:size-[15px] [&_svg]:shrink-0'

export function FilterButton({ active = false, className, ...props }: React.ComponentProps<'button'> & { active?: boolean }) {
  const look = active ? 'border-transparent bg-link font-bold text-accent-tx' : 'border-bar text-tx-2 hover:bg-surf-2'
  return <button type="button" className={cn(SHAPE, look, className)} {...props} />
}
