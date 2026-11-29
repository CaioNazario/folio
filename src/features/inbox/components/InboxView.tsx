import { useTranslation } from 'react-i18next'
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
      <div className="mx-auto max-w-[880px] px-10 pt-[72px] pb-[60px] drawer:px-4 drawer:pt-6 drawer:pb-10">
        <div className="flex items-baseline justify-between gap-4">
          <h1 className="m-0 text-[26px] font-semibold tracking-[-0.01em] text-tx-1">{t('inbox.title')}</h1>
          {canPickFolders() && (
            <button type="button" onClick={inbox.changeDir} className="cursor-pointer text-[12px] text-tx-8">
              {t('inbox.changeDir')}
            </button>
          )}
        </div>
        {inbox.dir && <p className="mt-1.5 mb-0 truncate font-mono text-[12px] text-tx-7">{inbox.dir}</p>}
        <InboxBody listing={inbox.listing} actions={actions} now={now} onChooseDir={inbox.changeDir} />
      </div>
    </div>
  )
}
