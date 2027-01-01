import type { TFunction } from 'i18next'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import type { Pages } from '../paged/types'
import type { ReaderState } from '../useReaderState'

type StageToolbarProps = { reader: ReaderState; pages: Pages | null; image: { width: number; height: number } | null }
type Status = { mode: string; zoom: string; pages: Pages | null; image: StageToolbarProps['image'] }

// "Preview · 100%", with the page of a PDF or the pixels of an image.
function statusText(t: TFunction, format: ReturnType<typeof useFormat>, { mode, zoom, pages, image }: Status): string {
  if (image) {
    const dimensions = t('document.stage.imageDimensions', { width: format.number(image.width), height: format.number(image.height) })
    return t('document.stage.statusImage', { mode, zoom, dimensions })
  }
  if (!pages) return t('document.stage.status', { mode, zoom })
  return t('document.stage.statusPaged', { mode, page: format.number(pages.current), total: format.number(pages.total), zoom })
}

// Stage toolbar (Design/specs/05-document-view.md). MD and TXT scroll
// continuously, so only the zoom shows; a PDF also shows its current page.
export function StageToolbar({ reader, pages, image }: StageToolbarProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const mode = t('document.stage.preview')
  const zoom = format.percent(reader.zoom / 100)
  const status = statusText(t, format, { mode, zoom, pages, image })
  return (
    <div className="flex items-center gap-2.5 border-b border-line-3 bg-surf-2 px-3 py-2">
      <span className="tabular-nums text-micro text-tx-5">{status}</span>
    </div>
  )
}

