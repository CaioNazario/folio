import type * as React from 'react'
import { cn } from '@/lib/utils'

// Card (Design/specs/06-components.md), clickable as a whole.
export function HomeCard({ className, ...props }: React.ComponentProps<'button'>) {
  return (
    <button
      type="button"
      className={cn(
        'card cursor-pointer p-[14px] text-left text-tx-2 transition-shadow duration-200 hover:shadow-lift',
        className,
      )}
      {...props}
    />
  )
}
