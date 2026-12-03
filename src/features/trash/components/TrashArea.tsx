import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import type { TrashItem } from '@/lib/bindings/TrashItem'
import type { TrashActions } from '../useTrashActions'
import { TrashList } from './TrashList'

type TrashAreaProps = { items: TrashItem[] | null; actions: Pick<TrashActions, 'ask' | 'restore'>; now: Date }

// The trash in the main area (Design/specs/13-lixeira.md): the header with
// "Esvaziar lixeira", then the list, or the empty text. Nothing under the
// header while the first listing loads.
export function TrashArea({ items, actions, now }: TrashAreaProps) {
  const { t } = useTranslation()
  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-[880px] px-10 pt-[72px] pb-[60px] drawer:px-4 drawer:pt-6 drawer:pb-10">
        <div className="flex items-baseline justify-between gap-4">
          <h1 className="m-0 text-[26px] font-semibold tracking-[-0.01em] text-tx-1">{t('trash.title')}</h1>
          {items && items.length > 0 && (
            <Button variant="danger" onClick={actions.ask} className="drawer:min-h-11">
              {t('trash.emptyAction')}
            </Button>
          )}
        </div>
        <p className="mt-1.5 mb-0 text-[12px] text-tx-8">{t('trash.subtitle')}</p>
        {items?.length === 0 && <p className="mt-10 mb-0 text-[13px] text-tx-8">{t('trash.isEmpty')}</p>}
        {items && items.length > 0 && <TrashList items={items} now={now} onRestore={actions.restore} />}
      </div>
    </div>
  )
}
