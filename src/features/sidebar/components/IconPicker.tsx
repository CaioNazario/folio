import { Folder, type LucideIcon } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { ContextMenuItem, ContextMenuSub, ContextMenuSubContent, ContextMenuSubTrigger } from '@/components/ui/context-menu'
import { FOLDER_ICON_NAMES, FOLDER_ICONS, type FolderIconName } from '@/components/ui/folder-icons'
import { cn } from '@/lib/utils'

type IconPickerProps = { current: string | null; onPick: (icon: FolderIconName | null) => void }

type Choice = { name: FolderIconName | null; Icon: LucideIcon }

const CHOICES: Choice[] = [{ name: null, Icon: Folder }, ...FOLDER_ICON_NAMES.map((name) => ({ name, Icon: FOLDER_ICONS[name] }))]

// "Ícone" of the folder menu (Design/specs/03-sidebar.md, "Ícone de projeto e
// pasta"): a grid of the closed list, the default folder first; the current
// icon is marked, and a choice applies at once.
export function IconPicker({ current, onPick }: IconPickerProps) {
  const { t } = useTranslation()
  return (
    <ContextMenuSub>
      <ContextMenuSubTrigger>
        <Folder aria-hidden="true" />
        {t('folders.icon')}
      </ContextMenuSubTrigger>
      <ContextMenuSubContent className="grid min-w-0 grid-cols-4 gap-1 drawer:justify-items-center">
        {CHOICES.map(({ name, Icon }) => (
          <ContextMenuItem
            key={name ?? 'default'}
            aria-label={t(`folders.icons.${name ?? 'default'}`)}
            title={t(`folders.icons.${name ?? 'default'}`)}
            aria-current={name === current ? 'true' : undefined}
            onSelect={() => onPick(name)}
            className={cn('size-[38px] justify-center p-0 text-icon drawer:size-12 drawer:min-h-0 drawer:p-0', name === current && 'border border-nav-accent')}
          >
            <Icon aria-hidden="true" />
          </ContextMenuItem>
        ))}
      </ContextMenuSubContent>
    </ContextMenuSub>
  )
}
