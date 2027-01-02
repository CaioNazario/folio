import type { KeyboardEvent } from 'react'
import { pageMove } from '@/features/document/pageScroll'

// The page keys belong to a dropdown of the book while it is open, not to the
// book behind it.
export const keepPageKeys = (event: KeyboardEvent<HTMLElement>) => pageMove(event.key) && event.stopPropagation()
