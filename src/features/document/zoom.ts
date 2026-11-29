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
