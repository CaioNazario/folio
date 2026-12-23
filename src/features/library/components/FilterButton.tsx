import { ChevronDown, type LucideIcon } from 'lucide-react'
import type * as React from 'react'
import { cn } from '@/lib/utils'

type FilterButtonProps = React.ComponentProps<'button'> & { icon: LucideIcon; active: boolean }

// The button of one filter; inverted while the filter is on.
export function FilterButton({ icon: Icon, active, children, ...props }: FilterButtonProps) {
  return (
    <button
      type="button"
      {...props}
      className={cn(
        'inline-flex h-9 max-w-[260px] cursor-pointer items-center gap-[7px] rounded-9 border px-[13px] text-ui outline-none focus-visible:border-line-9',
        active ? 'border-transparent bg-tx-1 font-semibold text-bg' : 'border-line-6 text-tx-2 hover:bg-surf-2',
      )}
    >
      <Icon size={15} aria-hidden="true" className="shrink-0" />
      <span className="truncate">{children}</span>
      <ChevronDown size={14} aria-hidden="true" className="shrink-0" />
    </button>
  )
}
