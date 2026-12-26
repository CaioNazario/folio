import { useTranslation } from 'react-i18next'
import type { TrashItem } from '@/lib/bindings/TrashItem'
import { TrashRow } from './TrashRow'

type TrashListProps = { items: TrashItem[]; now: Date; onRestore: (item: TrashItem) => void }

// The items of the trash, the most recently deleted first, in the card of the
// inbox list (Design/specs/13-lixeira.md).
export function TrashList({ items, now, onRestore }: TrashListProps) {
  const { t } = useTranslation()
  return (
    <ul aria-label={t('trash.title')} className="card mt-[18px] overflow-hidden">
      {items.map((item) => (
        <TrashRow key={item.id} item={item} now={now} onRestore={onRestore} />
      ))}
    </ul>
  )
}
