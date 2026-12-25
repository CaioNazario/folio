import type * as React from 'react'
import { cn } from '@/lib/utils'

// Text field (Design/specs/06-components.md, "Campo de texto"). aria-invalid
// turns the border to --danger.
function Input({ className, type = 'text', ...props }: React.ComponentProps<'input'>) {
  return (
    <input
      type={type}
      data-slot="input"
      className={cn(
        'rounded-12 border border-line-3 bg-surf-2 px-[11px] py-1.5 text-ui text-tx-1 outline-none placeholder:text-tx-8 focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link aria-invalid:border-danger',
        className,
      )}
      {...props}
    />
  )
}

export { Input }
