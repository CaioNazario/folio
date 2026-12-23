import { ArrowLeft, PanelLeft } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { useHeaderNavigation } from '../headerNavigation'

// Back and show/hide the sidebar. The drawer layout has its menu button and
// Android's back, and fullscreen has the drawer: neither shows these.
export function HeaderNavigationButtons() {
  const { t } = useTranslation()
  const navigation = useHeaderNavigation()
  if (!navigation) return null
  return (
    <div className="flex gap-1.5 drawer:hidden">
      <Button variant="icon" title={t('document.back')} aria-label={t('document.back')} onClick={navigation.onBack}>
        <ArrowLeft />
      </Button>
      <Button variant="icon" title={t('document.toggleSidebar')} aria-label={t('document.toggleSidebar')} onClick={navigation.onToggleSidebar}>
        <PanelLeft />
      </Button>
    </div>
  )
}
