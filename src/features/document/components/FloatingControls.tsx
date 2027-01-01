import { ZoomIn, ZoomOut } from 'lucide-react'
import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useFormat } from '@/lib/i18n/useFormat'
import type { ReaderState } from '../useReaderState'
import { useZoomFlash } from '../useZoomFlash'
import { MAX_ZOOM, MIN_ZOOM } from '../zoom'
import { FullscreenButton } from './FullscreenButton'

type ZoomButtonProps = { label: string; zoom: string; atLimit: boolean; onClick: () => void; children: ReactNode }

// At the limit the button stays focusable: `disabled` would drop the focus.
function ZoomButton({ label, zoom, atLimit, onClick, children }: ZoomButtonProps) {
  const { t } = useTranslation()
  return (
    <Button
      variant="floating"
      title={t('document.stage.zoomHint', { label, zoom })}
      aria-label={label}
      aria-disabled={atLimit}
      onClick={atLimit ? undefined : onClick}
    >
      {children}
    </Button>
  )
}

// The zoom and fullscreen buttons over the bottom right corner of the stage,
// above the sheet tabs (Design/specs/05-document-view.md, "Botões flutuantes").
export function FloatingControls({ reader }: { reader: ReaderState }) {
  const { t } = useTranslation()
  const format = useFormat()
  const zoom = format.percent(reader.zoom / 100)
  const flashing = useZoomFlash(reader.zoom)
  return (
    <div className="absolute right-7 bottom-[calc(28px+var(--stage-foot,0px))] z-10 flex flex-col items-end gap-[9px]">
      <div className="relative flex flex-col gap-[9px]">
        <span aria-live="polite" className="pointer-events-none absolute top-1/2 right-full mr-[9px] -translate-y-1/2">
          {flashing && (
            <span className="block rounded-9 border border-bar bg-surf-2 px-2.5 py-1 text-meta tabular-nums text-tx-2 shadow-page">
              {zoom}
            </span>
          )}
        </span>
        <ZoomButton label={t('document.stage.zoomIn')} zoom={zoom} atLimit={reader.zoom >= MAX_ZOOM} onClick={reader.zoomIn}>
          <ZoomIn />
        </ZoomButton>
        <ZoomButton label={t('document.stage.zoomOut')} zoom={zoom} atLimit={reader.zoom <= MIN_ZOOM} onClick={reader.zoomOut}>
          <ZoomOut />
        </ZoomButton>
      </div>
      <FullscreenButton variant="floating" fullscreen={reader.fullscreen} onToggle={reader.toggleFullscreen} />
    </div>
  )
}
