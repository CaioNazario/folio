import type * as React from 'react'
import { cn } from '@/lib/utils'

// The filter button of the Home and, compact, of the sidebar search
// (Design/specs/04-home.md, "Filtros"; Design/specs/03-sidebar.md, "Busca").
// 44px to touch (12-android.md).
const SHAPE =
  'inline-flex h-9 shrink-0 cursor-pointer items-center justify-center gap-[7px] rounded-9 border px-[13px] text-ui leading-[21px] whitespace-nowrap outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link drawer:min-h-11 android:min-h-11 [&_svg]:pointer-events-none [&_svg]:size-[15px] [&_svg]:shrink-0'

// The compact one draws a small chip inside the button, which grows to the
// touch target around it in the drawer and on Android.
const TARGET =
  'group inline-flex shrink-0 cursor-pointer items-center justify-center rounded-10 outline-none drawer:min-h-11 drawer:min-w-11 android:min-h-11 android:min-w-11'
const CHIP =
  'rounded-10 border px-2 py-0.5 text-micro group-focus-visible:outline-solid group-focus-visible:outline-2 group-focus-visible:outline-offset-2 group-focus-visible:outline-link'

const ACTIVE = 'border-transparent bg-link font-bold text-accent-tx'
const IDLE = 'border-bar text-tx-2'

type FilterButtonProps = React.ComponentProps<'button'> & { active?: boolean; compact?: boolean }

export function FilterButton({ active = false, compact = false, className, children, ...props }: FilterButtonProps) {
  if (compact) {
    return (
      <button type="button" className={cn(TARGET, className)} {...props}>
        <span className={cn(CHIP, active ? ACTIVE : [IDLE, 'group-hover:bg-surf-2'])}>{children}</span>
      </button>
    )
  }
  const look = active ? ACTIVE : [IDLE, 'hover:bg-surf-2']
  return (
    <button type="button" className={cn(SHAPE, look, className)} {...props}>
      {children}
    </button>
  )
}
