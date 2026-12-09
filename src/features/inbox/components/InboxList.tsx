import { useTranslation } from 'react-i18next'
import { FormatChip } from '@/components/ui/format-chip'
import { useFormat } from '@/lib/i18n/useFormat'
import type { InboxActions, InboxItem } from '../types'
import { ItemContextMenu } from './ItemContextMenu'
import { ItemControls } from './ItemControls'

type InboxListProps = { items: InboxItem[]; actions: InboxActions; now: Date }

// The documents of the inbox, most recent first, in the style of "Continuar
// de onde parou" (Design/specs/04-home.md): name, format, size and age. The
// name opens the preview; "Mover para…" and "Mais" sit at the end.
export function InboxList({ items, actions, now }: InboxListProps) {
  const { t } = useTranslation()
  const format = useFormat()
  return (
    <ul aria-label={t('inbox.title')} className="mt-8 overflow-hidden rounded-18 border-2 border-line-8">
      {items.map((item) => (
        <ItemContextMenu key={item.key} item={item} actions={actions}>
        <li className="flex items-center gap-3 border-b border-line-3 bg-surf-2 py-2 pr-2 pl-[14px] last:border-b-0">
          <button
            type="button"
            onClick={() => actions.onOpen(item)}
            className="flex min-w-0 flex-1 cursor-pointer items-center gap-3 text-left"
          >
            <FormatChip format={item.format} />
            <span className="min-w-0 truncate text-[13px] text-tx-2">{item.name}</span>
            {!item.valid && <span className="text-[12px] whitespace-nowrap text-tx-8">{t('inbox.invalid')}</span>}
            <span className="text-[12px] whitespace-nowrap text-tx-8">{format.size(item.size)}</span>
            <span className="ml-auto font-mono text-[11px] whitespace-nowrap text-tx-10">
              {format.relativeTime(item.modifiedAt, now)}
            </span>
          </button>
          <ItemControls item={item} actions={actions} />
        </li>
        </ItemContextMenu>
      ))}
    </ul>
  )
}
