import { Heading } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useFormat } from '@/lib/i18n/useFormat'

type TableToolbarProps = { rows: number; complete: boolean; hasHeader: boolean; onToggleHeader: () => void }

// Stage toolbar of a table (Design/specs/15-tabela.md, "Toolbar"): the row
// count and the header toggle.
export function TableToolbar({ rows, complete, hasHeader, onToggleHeader }: TableToolbarProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const label = t('table.headerToggle')
  return (
    <div className="flex items-center gap-[10px] border-b border-line-3 px-3 py-1.5">
      <span className="tabular-nums text-caption text-tx-5">{t(complete ? 'table.rows' : 'table.rowsSoFar', { rows: format.number(rows) })}</span>
      <Button
        variant="iconSmall"
        title={label}
        aria-label={label}
        aria-pressed={hasHeader}
        onClick={onToggleHeader}
        className="ml-auto aria-pressed:bg-line-6 aria-pressed:text-tx-1 drawer:size-11"
      >
        <Heading />
      </Button>
    </div>
  )
}
