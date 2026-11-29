import { Folder, FolderOpen } from 'lucide-react'
import { FOLDER_ICONS, isFolderIcon } from '@/components/ui/folder-icons'
import { cn } from '@/lib/utils'

const LAYER = 'absolute inset-0'
// Opacity 200ms ease, scale 260ms with the Folio curve (01-tokens.md, Motion).
const LAYER_MOTION = { transition: 'opacity 200ms ease, scale 260ms var(--ease-folio)' }

type FolderIconProps = { open: boolean; icon: string | null }

// Folder icon with the closed/open crossfade (Design/specs/03-sidebar.md); a
// chosen icon replaces it, with the same colors and no crossfade.
export function FolderIcon({ open, icon }: FolderIconProps) {
  const color = open ? 'text-nav-accent' : 'text-icon'
  if (isFolderIcon(icon)) {
    const Chosen = FOLDER_ICONS[icon]
    return <Chosen size={14} aria-hidden="true" className={cn('shrink-0 transition-colors duration-180 ease-in-out', color)} />
  }
  return (
    <span
      aria-hidden="true"
      className={cn(
        'relative size-[14px] shrink-0 transition-colors duration-180 ease-in-out',
        color,
      )}
    >
      <Folder size={14} style={LAYER_MOTION} className={cn(LAYER, open ? 'scale-90 opacity-0' : 'scale-100 opacity-100')} />
      <FolderOpen size={14} style={LAYER_MOTION} className={cn(LAYER, open ? 'scale-100 opacity-100' : 'scale-90 opacity-0')} />
    </span>
  )
}
