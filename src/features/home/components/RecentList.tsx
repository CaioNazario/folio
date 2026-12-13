import { useTranslation } from 'react-i18next'
import type { RecentItem } from '@/features/sidebar/types'
import { useFormat } from '@/lib/i18n/useFormat'
import type { HomeActions } from '../types'

type RecentListProps = Pick<HomeActions, 'onOpenDocument'> & { recents: RecentItem[]; now: Date; scrolls?: boolean }

// On the home the list scrolls inside its card; on "Recentes" it grows with the page.
const SCROLLS = 'max-h-[248px] overflow-y-auto overscroll-contain'

// Recent documents with project, size and age (Design/specs/04-home.md,
// "Continuar de onde parou"). A click opens the document.
export function RecentList({ recents, now, onOpenDocument, scrolls = false }: RecentListProps) {
  const { t } = useTranslation()
  const format = useFormat()
  const meta = (item: RecentItem) =>
    item.project ? t('home.recentMeta', { project: item.project, size: format.size(item.size) }) : format.size(item.size)
  return (
    <ul className={`mt-3 rounded-18 border-2 border-line-8 ${scrolls ? SCROLLS : 'overflow-hidden'}`}>
      {recents.map((item) => (
        <li key={item.id} className="border-b border-line-3 last:border-b-0">
          <button
            type="button"
            onClick={() => onOpenDocument({ id: item.id, name: item.name })}
            className="flex w-full cursor-pointer items-baseline gap-3 bg-surf-2 px-[14px] py-3 text-left hover:bg-hover-2"
          >
            <span className="min-w-0 truncate text-[13px] text-tx-2">{item.name}</span>
            <span className="text-[12px] whitespace-nowrap text-tx-8">{meta(item)}</span>
            <span className="ml-auto font-mono text-[11px] whitespace-nowrap text-tx-10">{format.relativeTime(item.openedAt, now)}</span>
          </button>
        </li>
      ))}
    </ul>
  )
}
