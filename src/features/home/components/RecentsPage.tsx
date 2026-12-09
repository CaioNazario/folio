import { useTranslation } from 'react-i18next'
import type { HomeActions } from '../types'
import { useAllRecents } from '../useAllRecents'
import { RecentList } from './RecentList'

type RecentsPageProps = Pick<HomeActions, 'onOpenDocument'> & { now: Date }

// "Recentes" (Design/specs/04-home.md, "Ver tudo"): every recent document,
// newest first, in the list of "Continuar de onde parou".
export function RecentsPage({ now, onOpenDocument }: RecentsPageProps) {
  const { t } = useTranslation()
  const recents = useAllRecents()
  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto max-w-[880px] px-10 pt-[72px] pb-[60px] drawer:px-4 drawer:pt-6 drawer:pb-10">
        <h1 className="m-0 text-[26px] font-semibold tracking-[-0.01em] text-tx-1">{t('home.allRecents')}</h1>
        {recents?.length === 0 && <p className="mt-3 mb-0 text-[13px] text-tx-8">{t('sidebar.recentsEmpty')}</p>}
        {recents && recents.length > 0 && <RecentList recents={recents} now={now} onOpenDocument={onOpenDocument} />}
      </div>
    </div>
  )
}
