import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'

// "4032 × 3024" in the bar (Design/specs/16-imagem.md, "Controles").
export function ImageDimensions({ width, height }: { width: number; height: number }) {
  const { t } = useTranslation()
  const format = useFormat()
  return (
    <span className="whitespace-nowrap text-caption tabular-nums text-tx-8">
      {t('document.stage.imageDimensions', { width: format.number(width), height: format.number(height) })}
    </span>
  )
}
