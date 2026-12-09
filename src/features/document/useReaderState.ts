import { type SetStateAction, useState } from 'react'
import type { Fitter } from './paged/types'
import { DEFAULT_ZOOM, MAX_ZOOM, MIN_ZOOM, stepZoom } from './zoom'

const clamp = (zoom: number) => Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom))

// "Ajustar ao conteúdo" (Design/specs/12-android.md): on, it keeps the zoom
// it replaced; pressed again, it gives that zoom back.
function useFit(zoom: number, setZoom: (zoom: SetStateAction<number>) => void) {
  const [before, setBefore] = useState<number | null>(null)
  const toggle = (fit: Fitter) => {
    if (before !== null) {
      setBefore(null)
      return setZoom(before)
    }
    const fitted = fit()
    if (fitted === null) return
    setBefore(zoom)
    setZoom(fitted)
  }
  const zoomTo = (next: SetStateAction<number>) => {
    setBefore(null)
    setZoom(next)
  }
  return { fitted: before !== null, toggle, zoomTo }
}

// Zoom and fullscreen. Lives with the main area, so the zoom is the same for
// every document during the session (specs/07-reader.md). Any other zoom
// leaves "Ajustar ao conteúdo".
export function useReaderState() {
  const [zoom, setZoom] = useState(DEFAULT_ZOOM)
  const [fullscreen, setFullscreen] = useState(false)
  const { fitted, toggle, zoomTo } = useFit(zoom, setZoom)
  return {
    zoom,
    fullscreen,
    fitted,
    zoomIn: () => zoomTo((value) => stepZoom(value, 1)),
    zoomOut: () => zoomTo((value) => stepZoom(value, -1)),
    resetZoom: () => zoomTo(DEFAULT_ZOOM),
    setZoom: (value: number) => zoomTo(clamp(value)),
    toggleFit: toggle,
    toggleFullscreen: () => setFullscreen((value) => !value),
    exitFullscreen: () => setFullscreen(false),
  }
}

export type ReaderState = ReturnType<typeof useReaderState>
