import { PanelLeftOpen } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'

// What stays of the collapsed sidebar (Design/specs/02-layout.md, "Recolher a
// sidebar"): a narrow strip with the button that shows it again.
export function SidebarRail({ onExpand }: { onExpand: () => void }) {
  const { t } = useTranslation()
  return (
    <div className="flex w-[44px] shrink-0 flex-col items-center border-r border-surf-4 bg-bg">
      <div className="flex h-[46px] items-center">
        <Button variant="iconSmall" title={t('shell.expandSidebar')} aria-label={t('shell.expandSidebar')} onClick={onExpand}>
          <PanelLeftOpen />
        </Button>
      </div>
    </div>
  )
}
