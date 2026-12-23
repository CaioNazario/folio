import { Heading } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { ToolbarControls } from '@/features/document/components/StageToolbar'
import type { ReaderState } from '@/features/document/useReaderState'
import { useFormat } from '@/lib/i18n/useFormat'

type TableToolbarProps = { reader: ReaderState; rows: number; complete: boolean; hasHeader: boolean; onToggleHeader: () => void }

// Stage toolbar of a table (Design/specs/15-tabela.md, "Toolbar"): the row
// count, the header toggle, the zoom and the fullscreen.
export function TableToolbar({ reader, rows, complete, hasHeader, onToggleHeader }: TableToolbarProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const label = t('table.headerToggle')
  return (
    <div className="flex items-center gap-[10px] border-b border-line-3 bg-surf-2 px-3 py-2">
      <span className="tabular-nums text-caption text-tx-5">{t(complete ? 'table.rows' : 'table.rowsSoFar', { rows: format.number(rows) })}</span>
      <ToolbarControls reader={reader}>
      <Button
        variant="iconSmall"
        title={label}
        aria-label={label}
        aria-pressed={hasHeader}
        onClick={onToggleHeader}
        className="aria-pressed:bg-line-6 aria-pressed:text-tx-1 drawer:size-11"
      >
        <Heading />
      </Button>
      </ToolbarControls>
    </div>
  )
}
