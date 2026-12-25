import { useTranslation } from 'react-i18next'
import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { TableCell } from '@/lib/bindings/TableCell'
import type { ActiveLanguage } from '@/lib/i18n/language'
import { type BooleanTexts, formatCell } from './cellFormat'
import { showsCheckbox } from './cellLook'

/** What a cell shows: its text, or the state of its check box. */
export type CellDisplay = { text: string; title: string; check: 'checked' | 'unchecked' | null }

/** The language a cell is written in, and its words for the booleans. */
export function useCellTexts(): { language: ActiveLanguage; booleans: BooleanTexts } {
  const { t, i18n } = useTranslation()
  const language: ActiveLanguage = i18n.language === 'en' ? 'en' : 'pt-BR'
  return { language, booleans: { true: t('table.true'), false: t('table.false') } }
}

// The text of a cell in the active language, and the title that goes with it.
export function useCellDisplay(cell: TableCell, style: CellStyle | undefined): CellDisplay {
  const { t } = useTranslation()
  const { language, booleans } = useCellTexts()
  const text = formatCell(cell, language, booleans)
  if (showsCheckbox(style, cell.kind)) {
    const check = cell.text === 'true' ? 'checked' : 'unchecked'
    return { text, title: t(`table.${check}`), check }
  }
  return { text, title: cell.truncated ? t('table.fieldCut') : text, check: null }
}
