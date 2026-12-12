import type { Size } from './geometry'

/** Where a fixed-layout page sits in the stage: the transform and the size it takes. */
export type Fit = { scale: number; x: number; y: number }

const round = (value: number) => Math.round(value * 10000) / 10000

// The page is drawn at its own size and scaled to fit the stage whole, in width and
// height, then centered; the zoom enlarges it from that fit (specs/14-epub.md, S11).
// A page larger than the stage starts at the corner and scrolls.
export function fitPage(stage: Size, page: Size, zoom: number): Fit {
  const fit = Math.min(stage.width / page.width, stage.height / page.height)
  const scale = round(fit * (zoom / 100))
  return { scale, x: Math.max(0, (stage.width - page.width * scale) / 2), y: Math.max(0, (stage.height - page.height * scale) / 2) }
}

export const fitTransform = ({ scale, x, y }: Fit) => `translate(${x}px, ${y}px) scale(${scale})`

/** The page of the chapter when it is fixed-layout and the book says its size. */
export function fixedPage(chapters: { layout: string; width: number | null; height: number | null }[], chapter: number): Size | null {
  const info = chapters[chapter - 1]
  if (info?.layout !== 'Fixed' || !info.width || !info.height) return null
  return { width: info.width, height: info.height }
}
