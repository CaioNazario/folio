import { PanelLeft } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from './button'
import { useViewButton, VIEW_BUTTON } from './sidebar-focus'
import { useSidebarState } from './sidebar-state'

// "Mostrar barra lateral", at the start of a view's header
// (Design/specs/02-layout.md, "Recolher a sidebar"): there while the sidebar is
// collapsed, or open over the content, where it takes the focus back. With
// `always`, as on the document, it also hides the sidebar.
export function SidebarButton({ always = false }: { always?: boolean }) {
  const { t } = useTranslation()
  const { available, open, overlay, toggle } = useSidebarState()
  const ref = useViewButton()
  if (!available || (!always && open && !overlay)) return null
  const label = open ? t('shell.toggleSidebar') : t('shell.expandSidebar')
  return (
    <Button ref={ref} {...VIEW_BUTTON} variant="icon" aria-expanded={open} aria-label={label} title={label} onClick={toggle} className="[&_svg]:size-[18px]">
      <PanelLeft aria-hidden="true" />
    </Button>
  )
}
