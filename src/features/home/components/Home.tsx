import { ArrowLeftRight, FolderPlus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { AllDocuments } from '@/features/library/components/AllDocuments'
import { ContinueReading } from '@/features/library/components/ContinueReading'
import { FilterBar } from '@/features/library/components/FilterBar'
import { SearchBar } from '@/features/library/components/SearchBar'
import { continueReading } from '@/features/library/order'
import type { Library } from '@/features/library/useLibrary'
import { useLibraryFilter } from '@/features/library/useLibraryFilter'
import type { LibraryState } from '@/features/library/useLibraryState'
import type { RowPin } from '@/features/sidebar/components/PinMenuItem'
import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import type { HomeActions } from '../types'

type HomeProps = { library: Library; state: LibraryState; pinOf: (id: string) => RowPin; actions: HomeActions; now: Date }

function HomeHeader({ onConvert, onNewProject }: Pick<HomeActions, 'onConvert' | 'onNewProject'>) {
  const { t } = useTranslation()
  const newProject = t('home.actions.newProject.title')
  return (
    <div className="flex flex-wrap items-center gap-2.5">
      <h1 className="m-0 min-w-0 flex-1 text-display font-semibold tracking-[-0.01em] text-tx-1">{t('home.title')}</h1>
      <Button onClick={onConvert}>
        <ArrowLeftRight size={15} aria-hidden="true" />
        {t('library.convert')}
      </Button>
      <Button variant="icon" aria-label={newProject} title={newProject} onClick={onNewProject}>
        <FolderPlus aria-hidden="true" />
      </Button>
    </div>
  )
}

// Loading, error and empty, when there is no grid to show.
function LibraryNotice({ library }: Pick<HomeProps, 'library'>) {
  const { t } = useTranslation()
  if (library.documents?.length) return null
  if (library.failed)
    return (
      <div role="alert" className="mt-7 flex flex-col items-start gap-3 text-ui text-tx-8">
        {t('library.failed')}
        <Button onClick={library.retry}>{t('library.retry')}</Button>
      </div>
    )
  return (
    <p role="status" className="mt-7 mb-0 text-ui text-tx-8">
      {t(library.documents ? 'library.empty' : 'library.loading')}
    </p>
  )
}

// The search, the filters and the documents they leave.
function LibraryContent({ documents, state, pinOf, actions, now }: Omit<HomeProps, 'library'> & { documents: LibraryDocument[] }) {
  const { t } = useTranslation()
  const filter = useLibraryFilter(documents, state)
  const title = filter.filtering ? t('library.results', { count: filter.found.length }) : t('library.all')
  return (
    <>
      <SearchBar filter={filter} />
      <FilterBar filter={filter} />
      {!filter.filtering && <ContinueReading documents={continueReading(documents)} now={now} onOpenDocument={actions.onOpenDocument} />}
      <AllDocuments state={state} documents={filter.found} title={title} pinOf={pinOf} onOpenDocument={actions.onOpenDocument} />
      {filter.found.length === 0 && (
        <div className="flex flex-col items-center gap-3 px-5 py-[70px] text-center text-ui text-tx-8">
          <p className="m-0">{t('library.noResults')}</p>
          <Button onClick={filter.clear}>{t('library.clearFilters')}</Button>
        </div>
      )}
    </>
  )
}

// Home, "Documentos": the library, shown when no document is open.
export function Home({ library, state, pinOf, actions, now }: HomeProps) {
  const documents = library.documents ?? []
  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto w-full max-w-[1180px] px-[34px] pt-[26px] pb-[50px] drawer:px-4 drawer:pt-4 drawer:pb-10">
        <HomeHeader onConvert={actions.onConvert} onNewProject={actions.onNewProject} />
        <LibraryNotice library={library} />
        {documents.length > 0 && <LibraryContent state={state} documents={documents} pinOf={pinOf} actions={actions} now={now} />}
      </div>
    </div>
  )
}
