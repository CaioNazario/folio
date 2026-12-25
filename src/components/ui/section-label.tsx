import type * as React from 'react'
import { cn } from '@/lib/utils'

// Section label (Design/specs/06-components.md, "Rótulo de seção"): never in
// capitals; size and tone follow the area.
const TONES = { sidebar: 'text-caption text-tx-8', home: 'text-heading text-tx-1' }

type SectionLabelProps = React.ComponentProps<'h2'> & { tone: keyof typeof TONES }

export function SectionLabel({ tone, className, ...props }: SectionLabelProps) {
  return <h2 className={cn('m-0 font-semibold', TONES[tone], className)} {...props} />
}
