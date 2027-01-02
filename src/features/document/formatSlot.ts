import { createContext } from 'react'

/** The place of the bar for the controls of the open format; null while the bar has none. */
export const FormatSlotContext = createContext<HTMLElement | null>(null)
