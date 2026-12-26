import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { Page } from '@/components/ui/page'
import { ViewTitle } from '@/components/ui/view-title'
import { canPickFolders } from '@/lib/platform'
import type { InboxActions, InboxModel } from '../types'
import { InboxBody } from './InboxBody'

type InboxViewProps = { inbox: InboxModel; actions: InboxActions; now: Date }

// The inbox in the main area (specs/09-entrada.md, "Interface"): the header
// with the folder and "Trocar pasta", then the list, laid out like the Home.
export function InboxView({ inbox, actions, now }: InboxViewProps) {
  const { t } = useTranslation()
  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <Page>
        <div className="flex items-center gap-2.5">
          <ViewTitle>{t('inbox.title')}</ViewTitle>
          {canPickFolders() && <Button onClick={inbox.changeDir}>{t('inbox.changeDir')}</Button>}
        </div>
        {inbox.dir && <p className="mt-1.5 mb-0 truncate text-meta text-tx-8">{inbox.dir}</p>}
        <InboxBody listing={inbox.listing} actions={actions} now={now} onChooseDir={inbox.changeDir} />
      </Page>
    </div>
  )
}
