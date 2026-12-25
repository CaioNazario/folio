import { Trash2 } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import type { SidebarTrash } from '../types'
import { NavRow, RowName } from './NavRow'

type TrashNavRowProps = { trash: SidebarTrash; onOpen: () => void }

// "Lixeira" (Design/specs/13-lixeira.md): a navigation row under the Entrada,
// with the count of items in tabular digits; the count is left out while the trash is
// empty or not listed yet.
export function TrashNavRow({ trash, onOpen }: TrashNavRowProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const shown = trash.count !== null && trash.count > 0
  const count = shown ? <span className="tabular-nums text-caption text-tx-1">{format.number(trash.count ?? 0)}</span> : null
  return (
    <NavRow label={t('sidebar.trash')} onClick={onOpen} current={trash.active} trailing={count} className={trash.active ? 'mt-1 bg-surf-4' : 'mt-1'}>
      <Trash2 size={13} className="shrink-0 text-tx-5" />
      <RowName>{t('sidebar.trash')}</RowName>
    </NavRow>
  )
}
