import { useTranslation } from 'react-i18next'
import { Page } from '@/components/ui/page'
import { ViewTitle } from '@/components/ui/view-title'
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
      <Page>
        <div className="flex items-center justify-between gap-4">
          <ViewTitle>{t('trash.title')}</ViewTitle>
          {items && items.length > 0 && (
            <Button variant="danger" onClick={actions.ask}>
              {t('trash.emptyAction')}
            </Button>
          )}
        </div>
        <p className="mt-1.5 mb-0 text-meta text-tx-8">{t('trash.subtitle')}</p>
        {items?.length === 0 && <p className="mt-10 mb-0 text-ui text-tx-8">{t('trash.isEmpty')}</p>}
        {items && items.length > 0 && <TrashList items={items} now={now} onRestore={actions.restore} />}
      </Page>
    </div>
  )
}
