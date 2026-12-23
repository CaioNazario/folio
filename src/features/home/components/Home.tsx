import { ArrowLeftRight, FolderPlus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { AllDocuments } from '@/features/library/components/AllDocuments'
import { ContinueReading } from '@/features/library/components/ContinueReading'
import { continueReading } from '@/features/library/order'
import type { Library } from '@/features/library/useLibrary'
import type { RowPin } from '@/features/sidebar/components/PinMenuItem'
import type { HomeActions } from '../types'

type HomeProps = { library: Library; pinOf: (id: string) => RowPin; actions: HomeActions; now: Date }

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

// Home, "Documentos": the library, shown when no document is open.
export function Home({ library, pinOf, actions, now }: HomeProps) {
  const documents = library.documents ?? []
  return (
    <div className="min-h-0 flex-1 overflow-y-auto">
      <div className="mx-auto w-full max-w-[1180px] px-[34px] pt-[26px] pb-[50px] drawer:px-4 drawer:pt-4 drawer:pb-10">
        <HomeHeader onConvert={actions.onConvert} onNewProject={actions.onNewProject} />
        <LibraryNotice library={library} />
        <ContinueReading documents={continueReading(documents)} now={now} onOpenDocument={actions.onOpenDocument} />
        {documents.length > 0 && <AllDocuments documents={documents} pinOf={pinOf} onOpenDocument={actions.onOpenDocument} />}
      </div>
    </div>
  )
}
