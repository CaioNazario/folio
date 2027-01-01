import { Library } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import { NavRow, RowCount, RowName } from './NavRow'

type LibraryRowProps = { total: number | null; current: boolean; onOpen: () => void }

// "Todos os documentos" (Design/specs/03-sidebar.md): the first navigation
// row, with the total of the workspace. It opens the Home.
export function LibraryRow({ total, current, onOpen }: LibraryRowProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const count = total === null ? null : <RowCount>{format.number(total)}</RowCount>
  return (
    <NavRow label={t('library.all')} onClick={onOpen} current={current} trailing={count}>
      <Library className="shrink-0" />
      <RowName>{t('library.all')}</RowName>
    </NavRow>
  )
}
