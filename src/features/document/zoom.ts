// Zoom from 50% to 300% in 10% steps (specs/07-reader.md, "Controles").
export const MIN_ZOOM = 50
export const MAX_ZOOM = 300
export const DEFAULT_ZOOM = 100
const STEP = 10

export function stepZoom(zoom: number, direction: 1 | -1): number {
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom + direction * STEP))
}

// The zoom a pinch gives: the zoom when the pinch started, scaled by how far
// the fingers moved apart, on the buttons' 10% steps and within the limits
// (Design/specs/12-android.md, "Visualização de documento").
export function pinchZoom(start: number, ratio: number): number {
  const stepped = Math.round((start * ratio) / STEP) * STEP
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, stepped))
}

/** Where the text of a page sits, as fractions of the page's width and height. */
export type ContentBox = { left: number; right: number; top: number }

/** How much of the stage width the fitted text fills, leaving a margin. */
const FILL = 0.94

// The zoom at which the text of a page, now at `zoom`, fills the stage width
// ("Ajustar ao conteúdo", Design/specs/12-android.md), within the limits.
export function fitZoom(zoom: number, box: ContentBox): number {
  const fitted = Math.round((zoom * FILL) / (box.right - box.left))
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, fitted))
}
