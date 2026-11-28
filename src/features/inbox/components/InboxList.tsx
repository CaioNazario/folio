import { useTranslation } from 'react-i18next'
import { FormatChip } from '@/components/ui/format-chip'
import { useFormat } from '@/lib/i18n/useFormat'
import type { InboxItem } from '../types'

type InboxListProps = { items: InboxItem[]; now: Date }

// The documents of the inbox, most recent first, in the style of "Continuar
// de onde parou" (Design/specs/04-home.md): name, format, size and age.
export function InboxList({ items, now }: InboxListProps) {
  const { t } = useTranslation()
  const format = useFormat()
  return (
    <ul aria-label={t('inbox.title')} className="mt-8 overflow-hidden rounded-18 border border-line-4">
      {items.map((item) => (
        <li key={item.key} className="flex items-center gap-3 border-b border-line-3 bg-surf-2 px-[14px] py-3 last:border-b-0">
          <FormatChip format={item.format} />
          <span className="min-w-0 truncate text-[13px] text-tx-2">{item.name}</span>
          {!item.valid && <span className="text-[12px] whitespace-nowrap text-tx-8">{t('inbox.invalid')}</span>}
          <span className="text-[12px] whitespace-nowrap text-tx-8">{format.size(item.size)}</span>
          <span className="ml-auto font-mono text-[11px] whitespace-nowrap text-tx-10">
            {format.relativeTime(item.modifiedAt, now)}
          </span>
        </li>
      ))}
    </ul>
  )
}
