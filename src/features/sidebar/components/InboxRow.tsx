import { Inbox } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { useFormat } from '@/lib/i18n/useFormat'
import type { SidebarInbox } from '../types'
import { NavRow, RowName } from './NavRow'

type InboxRowProps = { inbox: SidebarInbox; onOpen: () => void }

// "Entrada" (specs/09-entrada.md, "Interface"): a navigation row between
// Favoritos and Projetos, with the count in tabular digits like the project count.
export function InboxRow({ inbox, onOpen }: InboxRowProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const count = inbox.count === null ? null : <span className="rounded-full bg-inbox-badge/15 px-1.5 tabular-nums text-caption leading-[18px] font-medium text-inbox-badge">{format.number(inbox.count)}</span>
  return (
    <NavRow label={t('sidebar.inbox')} onClick={onOpen} current={inbox.active} trailing={count} className={inbox.active ? 'mt-1 bg-surf-4' : 'mt-1'}>
      <Inbox size={13} className="shrink-0 text-tx-5" />
      <RowName>{t('sidebar.inbox')}</RowName>
    </NavRow>
  )
}
