import type { ReadingPosition } from '@/lib/bindings/ReadingPosition'

/** Where a paged document opens: a page, or a page chosen once the total is known. */
export type PageStart = number | ((total: number) => number) | null

/** The page of a scroll fraction saved before the document opened by pages (specs/16-odt.md). */
export function pageOfScrollFraction(fraction: number, total: number): number {
  return Math.min(total, 1 + Math.floor(fraction * total))
}

/** The start a saved position gives a paged document; an old scroll fraction is converted once N is known. */
export function startOfPosition(position: ReadingPosition | null | undefined): PageStart {
  if (position?.kind === 'Page') return position.page
  if (position?.kind === 'Scroll') return (total) => pageOfScrollFraction(position.fraction, total)
  return null
}

/** The page to show, at most the last one, or null to stay on the first. */
export function resolvePageStart(start: PageStart, total: number): number | null {
  const page = typeof start === 'function' ? start(total) : start
  return page ? Math.min(page, total) : null
}
