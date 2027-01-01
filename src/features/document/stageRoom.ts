// The room left at the end of what scrolls so the floating buttons never hide
// its last lines (Design/specs/05-document-view.md, "Botões flutuantes"). It
// is not part of the text: fractions below 1 are measured without it.

import { fitStageEnd } from './useOverflows'

/** The height of the buttons and the gap under them. */
export const STAGE_END = 178
/** `STAGE_END` for the CSS: Tailwind needs the literal, so change them together. */
export const STAGE_END_CLASS = '[--stage-end:178px]'

const roomOf = (scroller: HTMLElement) => scroller.querySelector<HTMLElement>(':scope > [data-stage-end]')?.offsetHeight ?? 0

const fullRange = (scroller: HTMLElement) => Math.max(0, scroller.scrollHeight - scroller.clientHeight)

/** How far the text scrolls: its last line at the bottom of the stage. */
export const scrollRange = (scroller: HTMLElement) => Math.max(0, fullRange(scroller) - roomOf(scroller))

export function scrollFraction(scroller: HTMLElement): number {
  const range = scrollRange(scroller)
  return range === 0 ? 0 : Math.min(1, Math.max(0, scroller.scrollTop / range))
}

/** Where `fraction` is; 1 is the very end, the last lines above the buttons. */
export function scrollTopFor(scroller: HTMLElement, fraction: number): number {
  fitStageEnd(scroller) // a chapter just drawn may not have its room yet
  return fraction >= 1 ? fullRange(scroller) : fraction * scrollRange(scroller)
}
