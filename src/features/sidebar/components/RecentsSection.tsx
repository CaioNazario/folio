import { useTranslation } from 'react-i18next'
import { COVER_ROW, RowCover } from '@/features/library/components/RowCover'
import type { RecentItem, SidebarActions } from '../types'
import { pinKey } from '../sidebarData'
import { DocumentContextMenu } from './DocumentContextMenu'
import { EmptyNote } from './EmptyNote'
import { NavRow, RowName } from './NavRow'
import { PinButton } from './PinButton'
import { SidebarHeading } from './SidebarHeading'

type RecentsSectionProps = Pick<SidebarActions, 'onOpenDocument' | 'onTogglePin'> & {
  recents: RecentItem[]
  /** The empty text waits for the first answer. */
  loaded: boolean
  pinnedKeys: ReadonlySet<string>
}

// Recents (Design/specs/03-sidebar.md, "Recentes").
export function RecentsSection({ recents, loaded, pinnedKeys, onOpenDocument, onTogglePin }: RecentsSectionProps) {
  const { t } = useTranslation()
  return (
    <section aria-labelledby="sidebar-recents">
      <SidebarHeading id="sidebar-recents">{t('sidebar.recents')}</SidebarHeading>
      {loaded && recents.length === 0 && <EmptyNote>{t('sidebar.recentsEmpty')}</EmptyNote>}
      {recents.map((item) => {
        const pin = { pinned: pinnedKeys.has(pinKey({ kind: 'document', id: item.id })), onToggle: () => onTogglePin({ kind: 'document', id: item.id }) }
        return (
          <DocumentContextMenu key={item.id} document={item} pin={pin}>
            <NavRow
              label={item.name}
              onClick={() => onOpenDocument({ id: item.id, name: item.name })}
              trailing={<PinButton pinned={pin.pinned} onToggle={pin.onToggle} />}
              className={COVER_ROW}
            >
              <RowCover id={item.id} name={item.name} format={item.format} />
              <RowName>{item.name}</RowName>
            </NavRow>
          </DocumentContextMenu>
        )
      })}
    </section>
  )
}
