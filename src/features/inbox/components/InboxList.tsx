import { useTranslation } from 'react-i18next'
import { FormatChip } from '@/components/ui/format-chip'
import { RowText } from '@/components/ui/row-text'
import { useFormat } from '@/lib/i18n/useFormat'
import type { InboxActions, InboxItem } from '../types'
import { ItemContextMenu } from './ItemContextMenu'
import { ItemControls } from './ItemControls'

type InboxListProps = { items: InboxItem[]; actions: InboxActions; now: Date }

// The documents of the inbox, most recent first, in the style of "Continuar
// de onde parou" (Design/specs/04-home.md): name, format, size and age. The
// name opens the preview; "Mover para…" and "Mais" sit at the end. The button
// covers the whole row (its ::after), except those two, and only it lights it.
export function InboxList({ items, actions, now }: InboxListProps) {
  const { t } = useTranslation()
  const format = useFormat()
  return (
    <ul aria-label={t('inbox.title')} className="card mt-[18px] overflow-hidden">
      {items.map((item) => (
        <ItemContextMenu key={item.key} item={item} actions={actions}>
        <li className="relative flex items-center gap-3 border-b border-line-3 py-2 pr-2 pl-1 transition-colors duration-200 last:border-b-0 hover:has-[>button:hover]:bg-surf-2 has-[>button:active]:bg-surf-2">
          <button
            type="button"
            onClick={() => actions.onOpen(item)}
            className="flex min-w-0 flex-1 cursor-pointer items-center gap-3 self-stretch rounded-10 pl-2.5 text-left outline-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link focus-visible:outline-solid after:absolute after:inset-0"
          >
            <FormatChip format={item.format} />
            <RowText name={item.name}>
              {!item.valid && <span className="text-meta whitespace-nowrap text-tx-8">{t('inbox.invalid')}</span>}
              <span className="text-meta whitespace-nowrap text-tx-8">{format.size(item.size)}</span>
              <span className="ml-auto tabular-nums text-meta whitespace-nowrap text-tx-8 @max-[600px]:ml-0">
                {format.relativeTime(item.modifiedAt, now)}
              </span>
            </RowText>
          </button>
          <div className="relative">
            <ItemControls item={item} actions={actions} />
          </div>
        </li>
        </ItemContextMenu>
      ))}
    </ul>
  )
}
