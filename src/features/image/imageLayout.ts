// The geometry of the image display (Design/specs/16-imagem.md): the fit, the
// pan limits and the zoom around a point. Pure, in pixels.

export type Size = { width: number; height: number }
export type Point = { x: number; y: number }

export const NO_PAN: Point = { x: 0, y: 0 }

/** The scale that shows the whole image in the box; never above 1 (no enlarging). */
export function fitScale(image: Size, box: Size): number {
  if (image.width <= 0 || image.height <= 0) return 1
  return Math.min(1, box.width / image.width, box.height / image.height)
}

const limit = (shown: number, box: number) => Math.max(0, (shown - box) / 2)
const within = (value: number, max: number) => Math.min(max, Math.max(-max, value))

/** The pan kept so the image never leaves the box: only an image larger than it moves. */
export function clampPan(pan: Point, shown: Size, box: Size): Point {
  return {
    x: within(pan.x, limit(shown.width, box.width)),
    y: within(pan.y, limit(shown.height, box.height)),
  }
}

/** The pan that keeps the image point under `point` (from the box center) fixed when the scale changes. */
export function panAround(pan: Point, point: Point, ratio: number): Point {
  return {
    x: point.x - (point.x - pan.x) * ratio,
    y: point.y - (point.y - pan.y) * ratio,
  }
}
