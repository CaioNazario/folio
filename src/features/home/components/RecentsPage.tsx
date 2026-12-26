import { useTranslation } from 'react-i18next'
import { Page } from '@/components/ui/page'
import { ViewTitle } from '@/components/ui/view-title'
import type { HomeActions } from '../types'
import { useAllRecents } from '../useAllRecents'
import { RecentList } from './RecentList'

type RecentsPageProps = Pick<HomeActions, 'onOpenDocument'> & { now: Date }

// "Recentes" (Design/specs/04-home.md, "Ver tudo"): every recent document,
// newest first, in the list of "Onde você parou".
export function RecentsPage({ now, onOpenDocument }: RecentsPageProps) {
  const { t } = useTranslation()
  const recents = useAllRecents()
  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <Page>
        <ViewTitle>{t('home.allRecents')}</ViewTitle>
        {recents?.length === 0 && <p className="mt-3 mb-0 text-ui text-tx-8">{t('sidebar.recentsEmpty')}</p>}
        {recents && recents.length > 0 && <RecentList recents={recents} now={now} onOpenDocument={onOpenDocument} />}
      </Page>
    </div>
  )
}
