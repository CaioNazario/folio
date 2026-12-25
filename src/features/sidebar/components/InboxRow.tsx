import { Inbox } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import type { SidebarInbox } from '../types'
import { NavRow, RowCount, RowName } from './NavRow'

type InboxRowProps = { inbox: SidebarInbox; onOpen: () => void }

// "Entrada" (specs/09-entrada.md, "Interface"): the first navigation row, with
// the count of documents.
export function InboxRow({ inbox, onOpen }: InboxRowProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const count = inbox.count === null ? null : <RowCount>{format.number(inbox.count)}</RowCount>
  return (
    <NavRow label={t('sidebar.inbox')} onClick={onOpen} current={inbox.active} trailing={count}>
      <Inbox className="shrink-0" />
      <RowName>{t('sidebar.inbox')}</RowName>
    </NavRow>
  )
}
