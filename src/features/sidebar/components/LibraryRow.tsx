import { Library } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useSearchActions, useSearchValue } from '@/features/library/librarySearch-context'
import { isNarrowed } from '@/features/library/chosen'
import { useFormat } from '@/lib/i18n/useFormat'
import { NavRow, RowCount, RowName } from './NavRow'

type LibraryRowProps = { total: number | null; current: boolean; onOpen: () => void }

// "Todos os documentos" (Design/specs/03-sidebar.md): the first navigation
// row, with the total of the workspace. It opens the Home without a search or
// filters, and is selected while the Home is so.
export function LibraryRow({ total, current, onOpen }: LibraryRowProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const narrowed = useSearchValue(({ chosen }) => isNarrowed(chosen))
  const { clear } = useSearchActions()
  const openAll = () => {
    clear()
    onOpen()
  }
  const count = total === null ? null : <RowCount>{format.number(total)}</RowCount>
  return (
    <NavRow label={t('library.all')} onClick={openAll} current={current && !narrowed} trailing={count}>
      <Library className="shrink-0" />
      <RowName>{t('library.all')}</RowName>
    </NavRow>
  )
}
