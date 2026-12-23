import { ZoomIn, ZoomOut } from 'lucide-react'
import { type ComponentProps, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useFormat } from '@/lib/i18n/useFormat'
import { cn } from '@/lib/utils'
import type { ReaderState } from '../useReaderState'
import { MAX_ZOOM, MIN_ZOOM } from '../zoom'
import { FullscreenButton } from './FullscreenButton'

const FLOATING = 'size-11 justify-center rounded-12 shadow-pop drawer:size-11 [&_svg]:size-[18px]'

// How many times the zoom changed since the controls showed up.
function useZoomChanges(zoom: number): number {
  const [seen, setSeen] = useState({ zoom, changes: 0 })
  if (seen.zoom !== zoom) setSeen({ zoom, changes: seen.changes + 1 })
  return seen.changes
}

function ZoomButton({ label, zoom, ...props }: ComponentProps<typeof Button> & { label: string; zoom: string }) {
  const name = `${label} · ${zoom}`
  return <Button variant="iconSmall" title={name} aria-label={name} className={FLOATING} {...props} />
}

// Zoom and fullscreen, floating over the bottom right corner of the stage.
export function StageControls({ reader, raised }: { reader: ReaderState; raised: boolean }) {
  const { t } = useTranslation()
  const format = useFormat()
  const zoom = format.percent(reader.zoom / 100)
  const changes = useZoomChanges(reader.zoom)
  return (
    <div className={cn('absolute right-4 bottom-4 z-10 flex flex-col items-end gap-[9px]', raised && 'bottom-14')}>
      {changes > 0 && (
        <span key={changes} aria-hidden="true" className="pointer-events-none animate-zoom-flash rounded-9 bg-pop px-2 py-1 tabular-nums text-meta text-tx-1 shadow-pop">
          {zoom}
        </span>
      )}
      <ZoomButton label={t('document.stage.zoomIn')} zoom={zoom} disabled={reader.zoom >= MAX_ZOOM} onClick={reader.zoomIn}>
        <ZoomIn />
      </ZoomButton>
      <ZoomButton label={t('document.stage.zoomOut')} zoom={zoom} disabled={reader.zoom <= MIN_ZOOM} onClick={reader.zoomOut}>
        <ZoomOut />
      </ZoomButton>
      <FullscreenButton fullscreen={reader.fullscreen} onToggle={reader.toggleFullscreen} className={FLOATING} />
    </div>
  )
}
