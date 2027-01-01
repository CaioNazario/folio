import { Folder } from 'lucide-react'
import { COVER_ROW, RowCover } from '@/features/library/components/RowCover'
import { useTranslation } from 'react-i18next'
import type { FavoriteItem, FolderRef } from '../types'
import { DocumentContextMenu } from './DocumentContextMenu'
import { EmptyNote } from './EmptyNote'
import { FolderContextMenu } from './FolderContextMenu'
import { NavRow, RowName } from './NavRow'
import { PinButton } from './PinButton'
import { SidebarHeading } from './SidebarHeading'

type FavoritesSectionProps = {
  favorites: FavoriteItem[]
  onOpenFile: (id: string, name: string) => void
  onToggleFolder: (folder: FolderRef) => void
  onTogglePin: (target: FavoriteItem['target']) => void
}

// Favorites (Design/specs/03-sidebar.md, 3.3), in insertion order.
export function FavoritesSection({ favorites, onOpenFile, onToggleFolder, onTogglePin }: FavoritesSectionProps) {
  const { t } = useTranslation()
  return (
    <section aria-labelledby="sidebar-favorites">
      <SidebarHeading id="sidebar-favorites">{t('sidebar.favorites.title')}</SidebarHeading>
      {favorites.length === 0 && <EmptyNote>{t('sidebar.favorites.empty')}</EmptyNote>}
      {favorites.map(({ key, name, target, format }) => {
        const open = () => (target.kind === 'folder' ? onToggleFolder({ path: target.path, name }) : onOpenFile(target.id, name))
        const pin = { pinned: true, onToggle: () => onTogglePin(target) }
        const row = (
          <NavRow key={key} label={name} onClick={open} trailing={<PinButton pinned onToggle={pin.onToggle} />} className={target.kind === 'folder' ? undefined : COVER_ROW}>
            {target.kind === 'folder' ? <Folder className="shrink-0" /> : <RowCover id={target.id} name={name} format={format} />}
            <RowName>{name}</RowName>
          </NavRow>
        )
        if (target.kind === 'folder')
          return (
            <FolderContextMenu key={key} folder={{ path: target.path, name }} pin={pin}>
              {row}
            </FolderContextMenu>
          )
        return (
          <DocumentContextMenu key={key} document={{ id: target.id, name }} pin={pin}>
            {row}
          </DocumentContextMenu>
        )
      })}
    </section>
  )
}
