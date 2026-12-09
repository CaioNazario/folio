export type Size = { width: number; height: number }

// The scale at which a whole page fits in the stage, width and height.
export function pageFitScale(page: Size, stage: Size): number {
  return Math.min(stage.width / page.width, stage.height / page.height)
}

// The scale of 100% for a page with a gutter around it: the whole page in
// fullscreen, the stage width otherwise (specs/07-reader.md, Design/specs/14-fullscreen.md).
export function baseScale(page: Size, stage: Size, gutter: number, wholePage: boolean): number {
  const room = { width: stage.width - 2 * gutter, height: stage.height - 2 * gutter }
  return wholePage ? pageFitScale(page, room) : room.width / page.width
}
