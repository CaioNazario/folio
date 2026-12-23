import { ChevronLeft, PanelLeft } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'

type BookSidebarFrameProps = {
  collapsed: boolean
  onCollapse: () => void
  onLibrary: () => void
  /** Where the open book draws itself. */
  slotRef: (slot: HTMLElement | null) => void
}

// The sidebar while a book is open: the way back to the library, and the book below.
export function BookSidebarFrame({ collapsed, onCollapse, onLibrary, slotRef }: BookSidebarFrameProps) {
  const { t } = useTranslation()
  return (
    <aside
      aria-label={t('shell.sidebar')}
      hidden={collapsed}
      className="flex w-[max(196px,min(272px,24vw))] shrink-0 flex-col border-r border-surf-4 bg-bg-rail drawer:min-h-0 drawer:w-auto drawer:min-w-0 drawer:flex-1 drawer:border-r-0 drawer:select-none [&[hidden]]:hidden"
    >
      <div className="flex items-center justify-between gap-2 px-3 pt-3 pb-1">
        <Button onClick={onLibrary}>
          <ChevronLeft size={15} aria-hidden="true" />
          {t('epub.sidebar.library')}
        </Button>
        <Button variant="icon" title={t('shell.collapseSidebar')} aria-label={t('shell.collapseSidebar')} onClick={onCollapse}>
          <PanelLeft />
        </Button>
      </div>
      <div ref={slotRef} className="flex min-h-0 flex-1 flex-col" />
    </aside>
  )
}
