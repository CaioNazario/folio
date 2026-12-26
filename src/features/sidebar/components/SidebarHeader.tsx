import { PanelLeft } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { COLLAPSE_BUTTON } from '@/components/ui/sidebar-focus'
import { Logo } from '@/components/ui/logo'

type SidebarHeaderProps = { onHome: () => void; onCollapse: () => void }

// The sidebar's header (Design/specs/03-sidebar.md, 3.1): the logo, which
// goes back to the Home, and the button that collapses the sidebar
// (02-layout.md, "Recolher a sidebar"), which the Android drawer does not
// have (12-android.md, "Gaveta").
export function SidebarHeader({ onHome, onCollapse }: SidebarHeaderProps) {
  const { t } = useTranslation()
  return (
    <header className="flex h-[58px] shrink-0 items-center gap-1 pr-3 pl-4">
      <button type="button" onClick={onHome} aria-label={t('sidebar.home')} title={t('sidebar.home')} className="flex cursor-pointer rounded-8 drawer:min-h-11 drawer:items-center text-left outline-none focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-link">
        <Logo />
      </button>
      <Button {...COLLAPSE_BUTTON} variant="icon" className="ml-auto drawer:hidden" title={t('shell.collapseSidebar')} aria-label={t('shell.collapseSidebar')} onClick={onCollapse}>
        <PanelLeft />
      </Button>
    </header>
  )
}
