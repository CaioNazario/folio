import { useTranslation } from 'react-i18next'
import { SectionLabel } from '@/components/ui/section-label'
import type { Found } from '../librarySearcher'
import { SortMenu } from './SortMenu'
import { ViewToggle } from './ViewToggle'

function useTitle(found: Found | null) {
  const { t } = useTranslation()
  if (!found) return { title: t('library.all'), count: '' }
  if (!found.documents) return { title: t('library.resultsTitle'), count: '' }
  const count = t('library.results', { count: found.documents.length })
  return { title: count, count }
}

type HeaderProps = { id: string; sortable: boolean; found: Found | null }

// "Todos os documentos" or what a search came to, with the order and the view
// when there is something listed or a search that answered, even with nothing
// (Design/specs/04-home.md). The count is also told to screen readers, by an
// element that is there before it.
export function LibrarySectionHeader({ id, sortable, found }: HeaderProps) {
  const { title, count } = useTitle(found)
  return (
    <div className="mt-7 mb-[13px] flex items-baseline gap-2.5">
      <SectionLabel tone="home" id={id} className="min-w-0 flex-1">
        {title}
      </SectionLabel>
      <p aria-live="polite" aria-atomic="true" className="sr-only">
        {count}
      </p>
      {sortable && (
        <>
          <SortMenu />
          <ViewToggle />
        </>
      )}
    </div>
  )
}
