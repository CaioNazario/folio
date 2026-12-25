import type { ReactNode } from 'react'
import type { FolderRef } from '../types'
import { cn } from '@/lib/utils'

type NavRowProps = {
  label: string
  onClick: () => void
  children: ReactNode
  trailing?: ReactNode
  className?: string
  expanded?: boolean
  /** The row of the view open in the main area. */
  current?: boolean
  /** A project or folder that receives files dropped on it (specs/09-entrada.md). */
  drop?: FolderRef
}

// Sidebar navigation row (Design/specs/06-components.md). The main action is a
// button covering the row; trailing controls (pin, counts) sit beside it. In
// Android's drawer the row is a 44px touch target with a larger name
// (12-android.md, "Toque").
export function NavRow({ label, onClick, children, trailing, className, expanded, current, drop }: NavRowProps) {
  return (
    <div
      data-drop-path={drop && JSON.stringify(drop.path)}
      data-drop-name={drop?.name}
      className={cn(
        'group relative flex min-h-[38px] items-center gap-[11px] rounded-8 px-[11px] py-[5px] drawer:min-h-11 drawer:py-2.5',
        current ? 'bg-surf-3 text-tx-1' : 'text-tx-2 hover:bg-surf-2 active:bg-surf-2',
        className,
      )}
    >
      <button
        type="button"
        aria-label={label}
        aria-expanded={expanded}
        aria-current={current ? 'page' : undefined}
        onClick={onClick}
        className="absolute inset-0 cursor-pointer rounded-8 text-left outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link"
      />
      <span className="pointer-events-none relative flex min-w-0 flex-1 items-center gap-[11px]">{children}</span>
      {trailing && <span className="relative flex shrink-0 items-center gap-2">{trailing}</span>}
    </div>
  )
}

/** The count at the end of a row, in discreet text. */
export function RowCount({ children }: { children: ReactNode }) {
  return <span className="text-caption leading-[18.2px] text-tx-8 tabular-nums">{children}</span>
}

export function RowName({ children }: { children: ReactNode }) {
  return <span className="min-w-0 flex-1 truncate text-ui leading-[21px] drawer:text-heading">{children}</span>
}
