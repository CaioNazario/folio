import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'

// The strip under the grid when the reading stopped on a broken row: the
// rows before it stay (Design/specs/15-tabela.md, "Estados").
export function ReadFailedBand({ row }: { row: number }) {
  const { t } = useTranslation()
  const format = useFormat()
  return (
    <p role="status" className="m-0 border-t border-line-3 px-3 py-1.5 font-sans text-[12px] text-tx-8">
      {t('table.readFailedAfter', { row: format.number(row) })}
    </p>
  )
}
