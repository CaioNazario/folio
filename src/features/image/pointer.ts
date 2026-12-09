import type { Point } from './imageLayout'

/** Where an event is, from the center of `node` (the origin of the image's pan). */
export function fromCenter(event: { clientX: number; clientY: number }, node: HTMLElement): Point {
  const rect = node.getBoundingClientRect()
  return {
    x: event.clientX - rect.left - rect.width / 2,
    y: event.clientY - rect.top - rect.height / 2,
  }
}
