import type * as React from 'react'
import { cn } from '@/lib/utils'

// The platform's checkbox in the accent color (Design/v9/specs/telas/menu-autor.md).
export function Checkbox({ className, ...props }: Omit<React.ComponentProps<'input'>, 'type'>) {
  return (
    <input
      type="checkbox"
      className={cn('m-0 size-[17px] shrink-0 cursor-pointer accent-link outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link', className)}
      {...props}
    />
  )
}
