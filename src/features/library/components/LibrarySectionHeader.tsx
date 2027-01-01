import { useTranslation } from 'react-i18next'
import { SectionLabel } from '@/components/ui/section-label'
import { SortMenu } from './SortMenu'
import { ViewToggle } from './ViewToggle'

type HeaderProps = { id: string; sortable: boolean }

// "Todos os documentos", with the order and the view of what is listed; with
// nothing listed there is nothing to order (Design/specs/04-home.md).
export function LibrarySectionHeader({ id, sortable }: HeaderProps) {
  const { t } = useTranslation()
  return (
    <div className="mt-7 mb-[13px] flex items-baseline gap-2.5">
      <SectionLabel tone="home" id={id} className="min-w-0 flex-1">
        {t('library.all')}
      </SectionLabel>
      {sortable && (
        <>
          <SortMenu />
          <ViewToggle />
        </>
      )}
    </div>
  )
}
