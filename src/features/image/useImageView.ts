import { type RefObject, useState } from 'react'
import { stepZoom } from '@/features/document/zoom'
import { clampPan, fitScale, NO_PAN, overflowsBox, panAround, type Point, type Size } from './imageLayout'
import { useCtrlWheel } from './useCtrlWheel'
import { useDoubleTap } from './useDoubleTap'
import { useDragPan } from './useDragPan'

const FIT_ZOOM = 100
const DOUBLE_ZOOM = 200

// The size the image is shown at: the fit, then the zoom on top of it.
function shownSize(image: Size | null, box: Size, zoom: number): Size {
  if (!image) return { width: 0, height: 0 }
  const scale = fitScale(image, box) * (zoom / 100)
  return { width: image.width * scale, height: image.height * scale }
}

type Viewed = { image: Size | null; box: Size; zoom: number; onZoom: (zoom: number) => void; room: number }

// The shown size, pan and gestures of an image in a box: a zoom by the wheel
// or a double tap keeps the point under it in place (Design/specs/16-imagem.md).
export function useImageView({ image, box, zoom, onZoom, room }: Viewed, area: RefObject<HTMLElement | null>) {
  const shown = shownSize(image, box, zoom)
  const [raw, setRaw] = useState(NO_PAN)
  const pan = clampPan(raw, shown, box, room)
  const zoomAt = (next: number, point: Point) => {
    if (next === zoom) return
    setRaw(panAround(pan, point, next / zoom))
    onZoom(next)
  }
  useCtrlWheel(area, (direction, point) => zoomAt(stepZoom(zoom, direction), point))
  useDoubleTap(area, (point) => zoomAt(zoom === FIT_ZOOM ? DOUBLE_ZOOM : FIT_ZOOM, point))
  const overflows = overflowsBox(shown, box)
  return { shown, pan, overflows, ...useDragPan(pan, setRaw, overflows) }
}
