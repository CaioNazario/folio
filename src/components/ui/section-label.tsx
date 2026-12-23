import type * as React from 'react'
import { cn } from '@/lib/utils'

// Section label (Design/specs/06-components.md): 11/600, sentence case, tone per area.
const TONES = { sidebar: 'text-tx-5', home: 'text-tx-9' }

type SectionLabelProps = React.ComponentProps<'h2'> & { tone: keyof typeof TONES }

export function SectionLabel({ tone, className, ...props }: SectionLabelProps) {
  return (
    <h2 className={cn('m-0 text-caption font-semibold', TONES[tone], className)} {...props} />
  )
}
