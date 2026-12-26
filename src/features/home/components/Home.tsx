import { useTranslation } from 'react-i18next'
import { Page } from '@/components/ui/page'
import { ViewTitle } from '@/components/ui/view-title'
import type { HomeActions, HomeData } from '../types'
import { ContinueReading } from './ContinueReading'
import { ProjectCards } from './ProjectCards'
import { QuickActions } from './QuickActions'

type HomeProps = { data: HomeData; actions: HomeActions; now: Date }

// Home, "Documentos" (Design/specs/04-home.md): the main area when no
// document is open.
export function Home({ data, actions, now }: HomeProps) {
  const { t } = useTranslation()
  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <Page>
        <ViewTitle>{t('home.title')}</ViewTitle>
        <p className="mt-1.5 mb-0 text-ui text-tx-7">{t('home.subtitle')}</p>
        <QuickActions onImport={actions.onImport} onConvert={actions.onConvert} onNewProject={actions.onNewProject} />
        <ContinueReading
          recents={data.recents}
          now={now}
          onOpenDocument={actions.onOpenDocument}
          onSeeAllRecents={actions.onSeeAllRecents}
        />
        {data.projects.length > 0 && <ProjectCards projects={data.projects} onToggleProject={actions.onToggleProject} />}
      </Page>
    </div>
  )
}
