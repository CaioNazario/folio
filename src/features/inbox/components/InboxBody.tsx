import { useTranslation } from 'react-i18next'
import { canPickFolders } from '@/lib/platform'
import { Button } from '@/components/ui/button'
import { errorMessage } from '@/lib/i18n/errors'
import type { InboxActions, InboxListing } from '../types'
import { InboxList } from './InboxList'

type InboxBodyProps = { listing: InboxListing; actions: InboxActions; now: Date; onChooseDir: () => void }

// What is under the header: the documents, the empty text, or the missing
// folder with "Escolher pasta". Nothing while the first listing loads.
export function InboxBody({ listing, actions, now, onChooseDir }: InboxBodyProps) {
  const { t } = useTranslation()
  if (listing.status === 'loading') return null
  if (listing.status === 'missing') {
    return (
      <div className="mt-10 flex flex-col items-start gap-3">
        <p className="m-0 text-[13px] text-tx-7">{errorMessage(listing.error)}</p>
        {canPickFolders() && <Button onClick={onChooseDir}>{t('inbox.chooseDir')}</Button>}
      </div>
    )
  }
  if (listing.items.length === 0) return <p className="mt-10 mb-0 text-[13px] text-tx-8">{t('inbox.empty')}</p>
  return <InboxList items={listing.items} actions={actions} now={now} />
}
