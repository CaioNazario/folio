import type { CSSProperties } from 'react'
import { fitPage, fitTransform } from './fixedFit'
import { type Geometry, type Size, spreadWidth } from './geometry'

type Look = { page: Size | null; frame: Size; zoom: number; paginated: boolean; geometry: Geometry }

// The chapter's element: a fixed page keeps its own size and is scaled to the
// stage by a transform from the corner; a paginated text takes its column.
export function stageStyle({ page, frame, zoom, paginated, geometry }: Look): CSSProperties | undefined {
  if (page) return { width: page.width, height: page.height, flex: 'none', transformOrigin: '0 0', transform: fitTransform(fitPage(frame, page, zoom)) }
  return paginated ? { width: spreadWidth(geometry), height: geometry.height, marginBlock: 'auto' } : undefined
}
