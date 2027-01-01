import { type ReactNode, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { cn } from '@/lib/utils'
import type { DocumentFormat } from '@/features/document/types'
import { useBlobImage } from './useBlobImage'
import { useElementSize } from './useElementSize'
import { useImageView } from './useImageView'
import type { Size } from './imageLayout'

type ImageDisplayProps = {
  bytes: ArrayBuffer
  format: DocumentFormat
  /** The pixels the core read, after the EXIF orientation; null when it could not. */
  size: Size | null
  zoom: number
  onZoom: (zoom: number) => void
  /** Shown instead when the WebView cannot decode the bytes. */
  invalid: ReactNode
  /** The height the floating buttons take at the bottom of the stage. */
  room?: number
}

const MIME: Partial<Record<DocumentFormat, string>> = {
  jpeg: 'image/jpeg',
  png: 'image/png',
}

// A JPEG or PNG in the stage (Design/specs/16-imagem.md): centered, fitted to
// the stage and zoomed from the fit. The WebView applies the EXIF orientation.
export function ImageDisplay({ bytes, format, size, zoom, onZoom, invalid, room = 0 }: ImageDisplayProps) {
  const { t } = useTranslation()
  const area = useRef<HTMLDivElement>(null)
  const box = useElementSize(area)
  const picture = useBlobImage(bytes, MIME[format] ?? 'application/octet-stream')
  const [natural, setNatural] = useState<Size | null>(null)
  const view = useImageView({ image: size ?? natural, box, zoom, onZoom, room }, area)
  const [failed, setFailed] = useState(false)
  const known = (size ?? natural) !== null
  if (failed) return invalid
  return (
    <div
      ref={area}
      {...view.handlers}
      className={cn('relative size-full touch-none select-none overflow-hidden', view.overflows && (view.dragging ? 'cursor-grabbing' : 'cursor-grab'))}
    >
      <img
        ref={picture}
        alt={t('document.stage.imageLabel')}
        decoding="async"
        draggable={false}
        onError={() => setFailed(true)}
        onLoad={(event) =>
          setNatural({
            width: event.currentTarget.naturalWidth,
            height: event.currentTarget.naturalHeight,
          })
        }
        className={cn('absolute top-1/2 left-1/2 max-w-none -translate-x-1/2 -translate-y-1/2', !known && 'invisible')}
        style={{
          ...(known ? { width: view.shown.width, height: view.shown.height } : {}),
          transform: `translate(${view.pan.x}px, ${view.pan.y}px)`,
        }}
      />
    </div>
  )
}
