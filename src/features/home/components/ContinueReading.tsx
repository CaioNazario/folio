import { useTranslation } from 'react-i18next'
import { SectionLabel } from '@/components/ui/section-label'
import type { RecentItem } from '@/features/sidebar/types'
import type { HomeActions } from '../types'
import { RecentList } from './RecentList'

type ContinueReadingProps = Pick<HomeActions, 'onOpenDocument' | 'onSeeAllRecents'> & {
  recents: RecentItem[]
  now: Date
}

// "Onde você parou" (Design/specs/04-home.md): the sidebar's recents,
// with project and size. A click opens the document like in the sidebar.
export function ContinueReading({ recents, now, onOpenDocument, onSeeAllRecents }: ContinueReadingProps) {
  const { t } = useTranslation()
  return (
    <section aria-labelledby="home-continue" className="mx-auto mt-10 max-w-[640px]">
      <div className="flex items-baseline justify-between">
        <SectionLabel id="home-continue" tone="home">{t('home.continue')}</SectionLabel>
        <button type="button" onClick={onSeeAllRecents} className="cursor-pointer text-meta text-tx-8">
          {t('home.seeAll')}
        </button>
      </div>
      {recents.length > 0 && <RecentList recents={recents} now={now} onOpenDocument={onOpenDocument} scrolls />}
    </section>
  )
}
