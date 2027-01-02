import type { TFunction } from 'i18next'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import type { ReaderState } from '../useReaderState'

type StageToolbarProps = { reader: ReaderState; image: { width: number; height: number } | null }
type Status = { mode: string; zoom: string; image: StageToolbarProps['image'] }

// "Preview · 100%", with the pixels of an image.
function statusText(t: TFunction, format: ReturnType<typeof useFormat>, { mode, zoom, image }: Status): string {
  if (!image) return t('document.stage.status', { mode, zoom })
  const dimensions = t('document.stage.imageDimensions', { width: format.number(image.width), height: format.number(image.height) })
  return t('document.stage.statusImage', { mode, zoom, dimensions })
}

// The toolbar an image still has on the stage, and a table or a book without
// their own display (loading, failed).
export function StageToolbar({ reader, image }: StageToolbarProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const mode = t('document.stage.preview')
  const zoom = format.percent(reader.zoom / 100)
  const status = statusText(t, format, { mode, zoom, image })
  return (
    <div className="flex items-center gap-2.5 border-b border-line-3 bg-surf-2 px-3 py-2">
      <span className="tabular-nums text-micro text-tx-5">{status}</span>
    </div>
  )
}

