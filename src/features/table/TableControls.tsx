import { Heading } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useFormat } from '@/lib/i18n/useFormat'

type TableControlsProps = { rows: number; complete: boolean; hasHeader: boolean; onToggleHeader: () => void }

// The controls of a table in the bar (Design/specs/15-tabela.md, "Controles"):
// the row count and the header toggle.
export function TableControls({ rows, complete, hasHeader, onToggleHeader }: TableControlsProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const label = t('table.headerToggle')
  return (
    <>
      {/* A long count would take the name: a narrow bar leaves it to screen readers. */}
      <span className="whitespace-nowrap text-caption tabular-nums text-tx-5 @max-[479px]/bar:sr-only">{t(complete ? 'table.rows' : 'table.rowsSoFar', { rows: format.number(rows) })}</span>
      <Button
        variant="icon"
        title={label}
        aria-label={label}
        aria-pressed={hasHeader}
        onClick={onToggleHeader}
        className="aria-pressed:bg-line-6 aria-pressed:text-tx-1 [&_svg]:size-[18px]"
      >
        <Heading aria-hidden="true" />
      </Button>
    </>
  )
}
