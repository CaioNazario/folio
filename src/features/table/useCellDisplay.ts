import { useTranslation } from 'react-i18next'
import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { ActiveLanguage } from '@/lib/i18n/language'
import { formatCell } from './cellFormat'

/** What a cell shows: its text, or the state of its check box. */
export type CellDisplay = { text: string; title: string; check: 'checked' | 'unchecked' | null }

// The text of a cell in the active language, and the title that goes with it.
// A boolean with a check box shows its state instead of TRUE and FALSE.
export function useCellDisplay(cell: TableCell, style: CellStyle | undefined): CellDisplay {
  const { t, i18n } = useTranslation()
  const language: ActiveLanguage = i18n.language === 'en' ? 'en' : 'pt-BR'
  const text = formatCell(cell, language, { true: t('table.true'), false: t('table.false') })
  if (style?.checkbox && cell.kind === 'Boolean') {
    const check = cell.text === 'true' ? 'checked' : 'unchecked'
    return { text, title: t(`table.${check}`), check }
  }
  return { text, title: cell.truncated ? t('table.fieldCut') : text, check: null }
}
