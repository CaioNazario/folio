import { BookOpen, File, Folder, Image, Sheet, type LucideIcon } from 'lucide-react'
import type { Format } from '@/lib/bindings/Format'
import { useTranslation } from 'react-i18next'
import { SectionLabel } from '@/components/ui/section-label'
import type { FavoriteItem, FolderRef } from '../types'
import { DocumentContextMenu } from './DocumentContextMenu'
import { EmptyNote } from './EmptyNote'
import { FolderContextMenu } from './FolderContextMenu'
import { NavRow, RowName } from './NavRow'
import { PinButton } from './PinButton'

type FavoritesSectionProps = {
  favorites: FavoriteItem[]
  onOpenFile: (id: string, name: string) => void
  onToggleFolder: (folder: FolderRef) => void
  onTogglePin: (target: FavoriteItem['target']) => void
}

const FORMAT_ICONS: Partial<Record<Format, LucideIcon>> = { csv: Sheet, xlsx: Sheet, ods: Sheet, jpeg: Image, png: Image, epub: BookOpen }

const documentIcon = (format: FavoriteItem['format']) => (format && FORMAT_ICONS[format]) || File

// Favorites (Design/specs/03-sidebar.md, 3.3), in insertion order.
export function FavoritesSection({ favorites, onOpenFile, onToggleFolder, onTogglePin }: FavoritesSectionProps) {
  const { t } = useTranslation()
  return (
    <section aria-labelledby="sidebar-favorites">
      <SectionLabel id="sidebar-favorites" tone="sidebar" className="px-2 pt-[10px] pb-1.5">
        {t('sidebar.favorites.title')}
      </SectionLabel>
      {favorites.length === 0 && <EmptyNote>{t('sidebar.favorites.empty')}</EmptyNote>}
      {favorites.map(({ key, name, target, format }) => {
        const Icon = target.kind === 'folder' ? Folder : documentIcon(format)
        const open = () => (target.kind === 'folder' ? onToggleFolder({ path: target.path, name }) : onOpenFile(target.id, name))
        const pin = { pinned: true, onToggle: () => onTogglePin(target) }
        const row = (
          <NavRow key={key} label={name} onClick={open} trailing={<PinButton pinned onToggle={pin.onToggle} />}>
            <Icon size={13} className="shrink-0 text-tx-5" />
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
