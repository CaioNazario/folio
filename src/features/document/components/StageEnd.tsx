import { type CSSProperties, useRef } from 'react'
import { cn } from '@/lib/utils'
import { useOverflows } from '../useOverflows'

// The room of the floating buttons, last child of what scrolls; there only when
// that scrolls without it. Its height is `--stage-end`, unset in fullscreen,
// unless what scrolls gives its own (the sheet of Page.tsx).
export function StageEnd({ className, style }: { className?: string; style?: CSSProperties }) {
  const room = useRef<HTMLDivElement>(null)
  useOverflows(room, style?.top as number | undefined)
  return <div ref={room} aria-hidden="true" data-stage-end style={style} className={cn('hidden h-(--stage-end,0px) shrink-0 data-needed:block', className)} />
}
